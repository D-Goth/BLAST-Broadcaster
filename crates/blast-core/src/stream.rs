use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{fence, AtomicBool, AtomicU32, AtomicU8, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{Decoder, DecoderOptions, CODEC_TYPE_NULL, CODEC_TYPE_OPUS};
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::Time;

use crate::decode::{DecodeError, WAVE_BINS};
use crate::dsp::{db_to_gain, normalization_db, LoudnessMeter};

// [STR-01]
pub const STREAM_MIN_SECS: f64 = 600.0;
const SLOTS: usize = 48;
const RS_CHUNK: usize = 1024;
const EMPTY: usize = 0;
const WRITING: usize = usize::MAX;
pub const SILENCE_DB: f32 = -50.0;

// [STR-02]
struct Slot {
    tag: AtomicUsize,
    data: Box<[AtomicU32]>,
}

// [STR-03]
pub struct StreamPcm {
    chunk_frames: usize,
    slots: Box<[Slot]>,
    total: AtomicUsize,
    eof: AtomicBool,
    play_pos: AtomicUsize,
    gain: AtomicU32,
    audible_end: AtomicUsize,
    stop: AtomicBool,
    peaks: Box<[AtomicU8]>,
    analysed: AtomicBool,
}

impl StreamPcm {
    fn new(rate: u32, estimate: usize) -> Self {
        let chunk_frames = (rate as usize / 2).max(256);
        let slots = (0..SLOTS)
            .map(|_| Slot {
                tag: AtomicUsize::new(EMPTY),
                data: (0..chunk_frames * 2).map(|_| AtomicU32::new(0)).collect(),
            })
            .collect();
        Self {
            chunk_frames,
            slots,
            total: AtomicUsize::new(estimate),
            eof: AtomicBool::new(false),
            play_pos: AtomicUsize::new(0),
            gain: AtomicU32::new(1.0f32.to_bits()),
            audible_end: AtomicUsize::new(usize::MAX),
            stop: AtomicBool::new(false),
            peaks: (0..WAVE_BINS).map(|_| AtomicU8::new(0)).collect(),
            analysed: AtomicBool::new(false),
        }
    }

    pub fn frames(&self) -> usize {
        self.total.load(Ordering::Relaxed)
    }

    pub fn audible_end(&self) -> Option<usize> {
        match self.audible_end.load(Ordering::Relaxed) {
            usize::MAX => None,
            n => Some(n),
        }
    }

    pub fn analysed(&self) -> bool {
        self.analysed.load(Ordering::Acquire)
    }

    pub fn peaks(&self) -> Option<Vec<u8>> {
        self.analysed.load(Ordering::Acquire).then(|| {
            self.peaks
                .iter()
                .map(|p| p.load(Ordering::Relaxed))
                .collect()
        })
    }

    pub fn gain_db(&self) -> f32 {
        crate::dsp::gain_to_db(f32::from_bits(self.gain.load(Ordering::Relaxed)))
    }

    // [STR-04]
    #[inline]
    pub fn frame(&self, pos: usize) -> Option<(f32, f32)> {
        self.play_pos.store(pos, Ordering::Relaxed);
        let chunk = pos / self.chunk_frames;
        let off = (pos % self.chunk_frames) * 2;
        let slot = &self.slots[chunk % SLOTS];
        let t1 = slot.tag.load(Ordering::Acquire);
        if t1 != chunk + 1 {
            return None;
        }
        let l = f32::from_bits(slot.data[off].load(Ordering::Relaxed));
        let r = f32::from_bits(slot.data[off + 1].load(Ordering::Relaxed));
        fence(Ordering::Acquire);
        if slot.tag.load(Ordering::Relaxed) != t1 {
            return None;
        }
        let g = f32::from_bits(self.gain.load(Ordering::Relaxed));
        Some((l * g, r * g))
    }

    fn has(&self, chunk: usize) -> bool {
        self.slots[chunk % SLOTS].tag.load(Ordering::Acquire) == chunk + 1
    }

    // [STR-05]
    fn commit(&self, chunk: usize, data: &[f32]) {
        let slot = &self.slots[chunk % SLOTS];
        slot.tag.store(WRITING, Ordering::Relaxed);
        fence(Ordering::Release);
        for (i, cell) in slot.data.iter().enumerate() {
            cell.store(
                data.get(i).copied().unwrap_or(0.0).to_bits(),
                Ordering::Relaxed,
            );
        }
        slot.tag.store(chunk + 1, Ordering::Release);
    }

    fn play_chunk(&self) -> usize {
        self.play_pos.load(Ordering::Relaxed) / self.chunk_frames
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

// [STR-06]
pub struct StreamOwner {
    pub pcm: Arc<StreamPcm>,
}

impl std::fmt::Debug for StreamOwner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "StreamOwner({} images)", self.pcm.frames())
    }
}

impl Drop for StreamOwner {
    fn drop(&mut self) {
        self.pcm.stop.store(true, Ordering::Relaxed);
    }
}

// [STR-07]
struct Source {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track_id: u32,
    opus: Option<OpusSource>,
    buf: Option<SampleBuffer<f32>>,
}

// [STR-08]
struct OpusSource {
    dec: opus::Decoder,
    channels: usize,
    pre_skip: usize,
    skip: usize,
    pcm: Vec<f32>,
}

impl OpusSource {
    fn new(extra: Option<&[u8]>, channels: usize) -> Result<Self, DecodeError> {
        let pre_skip = extra
            .filter(|h| h.len() >= 12 && h.starts_with(b"OpusHead"))
            .map_or(312, |h| u16::from_le_bytes([h[10], h[11]]) as usize);
        let ch = if channels >= 2 {
            opus::Channels::Stereo
        } else {
            opus::Channels::Mono
        };
        Ok(Self {
            dec: opus::Decoder::new(48_000, ch)
                .map_err(|e| DecodeError::Format(format!("Opus : {e}")))?,
            channels: channels.clamp(1, 2),
            pre_skip,
            skip: pre_skip,
            pcm: vec![0.0; 5760 * 2],
        })
    }

    fn reset(&mut self, at_start: bool) {
        let _ = self.dec.reset_state();
        self.skip = if at_start { self.pre_skip } else { 0 };
    }

    fn decode(&mut self, data: &[u8], out: &mut Vec<f32>) {
        let Ok(n) = self.dec.decode_float(data, &mut self.pcm, false) else {
            return;
        };
        let skip = self.skip.min(n);
        self.skip -= skip;
        for f in skip..n {
            if self.channels == 1 {
                let s = self.pcm[f];
                out.extend_from_slice(&[s, s]);
            } else {
                out.extend_from_slice(&[self.pcm[2 * f], self.pcm[2 * f + 1]]);
            }
        }
    }
}

// [STR-09]
pub fn open_format(path: &Path) -> Result<symphonia::core::probe::ProbeResult, DecodeError> {
    let file = File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    Ok(symphonia::default::get_probe().format(
        &hint,
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    )?)
}

impl Source {
    fn open(path: &Path) -> Result<(Self, u32, Option<u64>), DecodeError> {
        let probed = open_format(path)?;
        let format = probed.format;
        let track = format
            .tracks()
            .iter()
            .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            .ok_or(DecodeError::NoAudioTrack)?;
        let params = track.codec_params.clone();
        let track_id = track.id;
        let (rate, opus, decoder): (u32, Option<OpusSource>, Box<dyn Decoder>) =
            if params.codec == CODEC_TYPE_OPUS {
                let ch = params.channels.map_or(2, |c| c.count());
                (
                    48_000,
                    Some(OpusSource::new(params.extra_data.as_deref(), ch)?),
                    Box::new(NullDecoder(params.clone())),
                )
            } else {
                let rate = params.sample_rate.ok_or(DecodeError::UnknownSampleRate)?;
                (
                    rate,
                    None,
                    symphonia::default::get_codecs().make(&params, &DecoderOptions::default())?,
                )
            };
        let n_frames = params.n_frames.map(|n| {
            if opus.is_some() {
                n.saturating_sub(opus.as_ref().map_or(0, |o| o.pre_skip as u64))
            } else {
                n
            }
        });
        Ok((
            Self {
                format,
                decoder,
                track_id,
                opus,
                buf: None,
            },
            rate,
            n_frames,
        ))
    }

    // [STR-10]
    fn next(&mut self, out: &mut Vec<f32>) -> Result<bool, DecodeError> {
        loop {
            let packet = match self.format.next_packet() {
                Ok(p) => p,
                Err(SymError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    return Ok(false)
                }
                Err(SymError::ResetRequired) => return Ok(false),
                Err(e) => return Err(e.into()),
            };
            if packet.track_id() != self.track_id {
                continue;
            }
            if let Some(o) = self.opus.as_mut() {
                o.decode(&packet.data, out);
                return Ok(true);
            }
            let decoded = match self.decoder.decode(&packet) {
                Ok(d) => d,
                Err(SymError::DecodeError(_)) => continue,
                Err(e) => return Err(e.into()),
            };
            let spec = *decoded.spec();
            let channels = spec.channels.count();
            let frames = decoded.frames();
            if frames == 0 || channels == 0 {
                continue;
            }
            if self
                .buf
                .as_ref()
                .is_none_or(|b| b.capacity() < decoded.capacity() * channels)
            {
                self.buf = Some(SampleBuffer::new(decoded.capacity() as u64, spec));
            }
            let Some(sb) = self.buf.as_mut() else {
                continue;
            };
            sb.copy_interleaved_ref(decoded);
            let data = sb.samples();
            if channels == 1 {
                for &s in &data[..frames] {
                    out.extend_from_slice(&[s, s]);
                }
            } else {
                for f in 0..frames {
                    out.extend_from_slice(&[data[f * channels], data[f * channels + 1]]);
                }
            }
            return Ok(true);
        }
    }

    fn seek(&mut self, secs: f64) -> bool {
        let ok = self
            .format
            .seek(
                SeekMode::Accurate,
                SeekTo::Time {
                    time: Time::from(secs.max(0.0)),
                    track_id: Some(self.track_id),
                },
            )
            .is_ok();
        self.decoder.reset();
        if let Some(o) = self.opus.as_mut() {
            o.reset(secs <= 0.0);
        }
        ok
    }
}

// [STR-11]
struct NullDecoder(symphonia::core::codecs::CodecParameters);

impl Decoder for NullDecoder {
    fn try_new(
        params: &symphonia::core::codecs::CodecParameters,
        _: &DecoderOptions,
    ) -> symphonia::core::errors::Result<Self> {
        Ok(Self(params.clone()))
    }

    fn supported_codecs() -> &'static [symphonia::core::codecs::CodecDescriptor] {
        &[]
    }

    fn reset(&mut self) {}

    fn codec_params(&self) -> &symphonia::core::codecs::CodecParameters {
        &self.0
    }

    fn decode(
        &mut self,
        _: &symphonia::core::formats::Packet,
    ) -> symphonia::core::errors::Result<symphonia::core::audio::AudioBufferRef<'_>> {
        Err(SymError::Unsupported("décodé par libopus"))
    }

    fn finalize(&mut self) -> symphonia::core::codecs::FinalizeResult {
        Default::default()
    }

    fn last_decoded(&self) -> symphonia::core::audio::AudioBufferRef<'_> {
        symphonia::core::audio::AudioBufferRef::F32(std::borrow::Cow::Owned(
            symphonia::core::audio::AudioBuffer::unused(),
        ))
    }
}

// [STR-12]
struct StreamResampler {
    rs: Option<SincFixedIn<f32>>,
    delay: usize,
    trim: usize,
    fifo: [Vec<f32>; 2],
}

impl StreamResampler {
    fn new(from: u32, to: u32) -> Result<Self, DecodeError> {
        if from == to {
            return Ok(Self {
                rs: None,
                delay: 0,
                trim: 0,
                fifo: [Vec::new(), Vec::new()],
            });
        }
        let params = SincInterpolationParameters {
            sinc_len: 256,
            f_cutoff: 0.95,
            interpolation: SincInterpolationType::Linear,
            oversampling_factor: 256,
            window: WindowFunction::BlackmanHarris2,
        };
        let rs = SincFixedIn::<f32>::new(to as f64 / from as f64, 1.0, params, RS_CHUNK, 2)
            .map_err(|e| DecodeError::Resample(e.to_string()))?;
        let delay = rs.output_delay();
        Ok(Self {
            rs: Some(rs),
            delay,
            trim: delay,
            fifo: [Vec::new(), Vec::new()],
        })
    }

    fn reset(&mut self) {
        if let Some(rs) = self.rs.as_mut() {
            rs.reset();
        }
        self.trim = self.delay;
        self.fifo.iter_mut().for_each(Vec::clear);
    }

    fn push(&mut self, interleaved: &[f32], out: &mut Vec<f32>, flush: bool) {
        let Some(rs) = self.rs.as_mut() else {
            out.extend_from_slice(interleaved);
            return;
        };
        for f in interleaved.chunks_exact(2) {
            self.fifo[0].push(f[0]);
            self.fifo[1].push(f[1]);
        }
        let mut emit = |o: Vec<Vec<f32>>, trim: &mut usize| {
            for (l, r) in o[0].iter().zip(&o[1]) {
                if *trim > 0 {
                    *trim -= 1;
                    continue;
                }
                out.extend_from_slice(&[*l, *r]);
            }
        };
        while self.fifo[0].len() >= RS_CHUNK {
            let input = [&self.fifo[0][..RS_CHUNK], &self.fifo[1][..RS_CHUNK]];
            if let Ok(o) = rs.process(&input, None) {
                emit(o, &mut self.trim);
            }
            self.fifo.iter_mut().for_each(|c| {
                c.drain(..RS_CHUNK);
            });
        }
        if flush {
            if !self.fifo[0].is_empty() {
                let input = [&self.fifo[0][..], &self.fifo[1][..]];
                if let Ok(o) = rs.process_partial(Some(&input), None) {
                    emit(o, &mut self.trim);
                }
                self.fifo.iter_mut().for_each(Vec::clear);
            }
            for _ in 0..4 {
                if let Ok(o) = rs.process_partial(None::<&[Vec<f32>]>, None) {
                    emit(o, &mut self.trim);
                }
            }
        }
    }
}

// [STR-13]
pub struct StreamOpen {
    pub owner: Arc<StreamOwner>,
    pub source_rate: u32,
}

// [STR-14]
pub fn estimate_secs(path: &Path) -> Option<f64> {
    let (_, rate, n) = Source::open(path).ok()?;
    n.map(|n| n as f64 / f64::from(rate))
}

// [STR-15]
pub fn open_stream(
    path: &Path,
    target_rate: u32,
    normalize: Option<f32>,
) -> Result<StreamOpen, DecodeError> {
    let (source, source_rate, n_frames) = Source::open(path)?;
    let n = n_frames.ok_or(DecodeError::Format("durée inconnue".into()))?;
    let estimate = (n as f64 * f64::from(target_rate) / f64::from(source_rate)).round() as usize;
    let pcm = Arc::new(StreamPcm::new(target_rate, estimate));
    let resampler = StreamResampler::new(source_rate, target_rate)?;
    let reader = pcm.clone();
    let p = path.to_path_buf();
    thread::Builder::new()
        .name("blast-flux".into())
        .spawn(move || feed(reader, source, resampler, target_rate))
        .map_err(DecodeError::Io)?;
    let scanner = pcm.clone();
    thread::Builder::new()
        .name("blast-analyse".into())
        .spawn(move || analyse(scanner, p, target_rate, normalize))
        .map_err(DecodeError::Io)?;
    Ok(StreamOpen {
        owner: Arc::new(StreamOwner { pcm }),
        source_rate,
    })
}

// [STR-16]
fn feed(pcm: Arc<StreamPcm>, mut src: Source, mut rs: StreamResampler, target_rate: u32) {
    let cf = pcm.chunk_frames;
    let mut next_chunk = 0usize;
    let mut chunk: Vec<f32> = Vec::with_capacity(cf * 2);
    let mut decoded = Vec::new();
    let mut produced = Vec::new();
    let mut at_eof = false;
    while !pcm.stopped() {
        let want = pcm.play_chunk();
        let stale = !pcm.has(want) && want != next_chunk;
        if stale || want > next_chunk {
            next_chunk = want;
            chunk.clear();
            let secs = (want * cf) as f64 / f64::from(target_rate);
            src.seek(secs);
            rs.reset();
            at_eof = false;
            pcm.eof.store(false, Ordering::Relaxed);
            continue;
        }
        if at_eof || next_chunk >= want + SLOTS - 1 {
            thread::sleep(Duration::from_millis(15));
            continue;
        }
        decoded.clear();
        produced.clear();
        let more = src.next(&mut decoded).unwrap_or_default();
        rs.push(&decoded, &mut produced, !more);
        let mut i = 0;
        while i < produced.len() {
            let room = cf * 2 - chunk.len();
            let take = room.min(produced.len() - i);
            chunk.extend_from_slice(&produced[i..i + take]);
            i += take;
            if chunk.len() == cf * 2 {
                pcm.commit(next_chunk, &chunk);
                next_chunk += 1;
                chunk.clear();
            }
        }
        if !more {
            let total = next_chunk * cf + chunk.len() / 2;
            if !chunk.is_empty() {
                pcm.commit(next_chunk, &chunk);
            }
            pcm.total.store(total, Ordering::Relaxed);
            pcm.eof.store(true, Ordering::Relaxed);
            at_eof = true;
        }
    }
}

// [STR-17]
fn analyse(pcm: Arc<StreamPcm>, path: PathBuf, target_rate: u32, normalize: Option<f32>) {
    let Ok((mut src, rate, n_src)) = Source::open(&path) else {
        return;
    };
    let n_src = n_src.unwrap_or(1).max(1) as usize;
    let mut bins = vec![0u8; WAVE_BINS];
    let mut meter = LoudnessMeter::new(rate as f32);
    let threshold = db_to_gain(SILENCE_DB);
    let mut frames = 0usize;
    let mut last_loud = 0usize;
    let mut buf = Vec::new();
    while !pcm.stopped() {
        buf.clear();
        match src.next(&mut buf) {
            Ok(true) => {}
            _ => break,
        }
        for (i, f) in buf.chunks_exact(2).enumerate() {
            let a = f[0].abs().max(f[1].abs());
            if a > threshold {
                last_loud = frames + i + 1;
            }
            let b = ((frames + i) * WAVE_BINS / n_src).min(WAVE_BINS - 1);
            let v = (a.min(1.0) * 255.0) as u8;
            if v > bins[b] {
                bins[b] = v;
            }
        }
        frames += buf.len() / 2;
        if normalize.is_some() {
            meter.push(&buf);
        }
    }
    if pcm.stopped() {
        return;
    }
    let scale = f64::from(target_rate) / f64::from(rate);
    pcm.audible_end
        .store((last_loud as f64 * scale) as usize, Ordering::Relaxed);
    if let (Some(target), Some(lufs)) = (normalize, meter.lufs()) {
        let db = normalization_db(lufs, meter.peak(), target);
        pcm.gain.store(db_to_gain(db).to_bits(), Ordering::Relaxed);
    }
    for (cell, v) in pcm.peaks.iter().zip(bins) {
        cell.store(v, Ordering::Relaxed);
    }
    pcm.analysed.store(true, Ordering::Release);
}

// [STR-19]
pub(crate) fn decode_all(path: &Path) -> Result<(Vec<f32>, u32), DecodeError> {
    let (mut src, rate, n) = Source::open(path)?;
    let mut out = Vec::with_capacity(n.unwrap_or(0) as usize * 2);
    while src.next(&mut out)? {}
    Ok((out, rate))
}

// [STR-18]
pub fn audible_end(samples: &[f32]) -> usize {
    let threshold = db_to_gain(SILENCE_DB);
    samples
        .chunks_exact(2)
        .rposition(|f| f[0].abs() > threshold || f[1].abs() > threshold)
        .map_or(0, |i| i + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_wav(path: &Path, rate: u32, secs: f32, silence_tail: f32) {
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create(path, spec).unwrap();
        let loud = (rate as f32 * secs) as usize;
        let quiet = (rate as f32 * silence_tail) as usize;
        for i in 0..loud + quiet {
            let s = if i < loud {
                ((i as f32 * 440.0 * 2.0 * std::f32::consts::PI / rate as f32).sin() * 12_000.0)
                    as i16
            } else {
                0
            };
            w.write_sample(s).unwrap();
            w.write_sample(s).unwrap();
        }
        w.finalize().unwrap();
    }

    fn wait<F: Fn() -> bool>(f: F) -> bool {
        for _ in 0..400 {
            if f() {
                return true;
            }
            thread::sleep(Duration::from_millis(10));
        }
        false
    }

    #[test]
    fn audible_end_skips_trailing_silence() {
        let mut s = vec![0.5f32; 200];
        s.extend(vec![0.0001; 100]);
        assert_eq!(audible_end(&s), 100);
        assert_eq!(audible_end(&[0.0; 8]), 0);
    }

    #[test]
    fn streams_resamples_seeks_and_analyses() {
        let dir = std::env::temp_dir().join(format!("blast-flux-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("long.wav");
        write_wav(&path, 44_100, 40.0, 3.0);
        let s = open_stream(&path, 48_000, Some(-16.0)).unwrap();
        let pcm = s.owner.pcm.clone();
        assert!((pcm.frames() as i64 - 43 * 48_000).abs() < 48);
        assert!(wait(|| pcm.frame(1000).is_some()));
        assert!(wait(|| pcm.frame(48_000).is_some()));
        let (l, r) = pcm.frame(48_000).unwrap_or((0.0, 0.0));
        assert!(l.abs() > 0.0 && (l - r).abs() < 1e-6);
        assert!(pcm.frame(40 * 48_000).is_none(), "hors de la fenêtre");
        assert!(
            wait(|| pcm.frame(40 * 48_000 + 10).is_some()),
            "saut en avant"
        );
        assert!(wait(|| pcm.frame(500).is_some()), "retour au début");
        assert!(wait(|| pcm.audible_end().is_some()));
        let p = pcm.peaks().unwrap();
        assert_eq!(p.len(), WAVE_BINS);
        assert!(
            p[10] > 60 && p[WAVE_BINS - 5] == 0,
            "son puis silence de fin"
        );
        let end = pcm.audible_end().unwrap();
        assert!((end as i64 - 40 * 48_000).abs() < 480, "{end}");
        assert!(
            (-8.0..-5.0).contains(&pcm.gain_db()),
            "sinus à environ -9,5 LUFS ramené vers -16 : {}",
            pcm.gain_db()
        );
        drop(s);
        assert!(wait(|| pcm.stopped()));
        let _ = std::fs::remove_dir_all(dir);
    }
}
