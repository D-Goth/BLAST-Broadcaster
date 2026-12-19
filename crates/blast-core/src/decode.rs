use std::fs::File;
use std::path::{Path, PathBuf};

use std::sync::Arc;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;

use symphonia::core::meta::{MetadataOptions, MetadataRevision, StandardTagKey, StandardVisualKey};
use symphonia::core::probe::Hint;

use crate::resample;

// [DEC-01]
#[derive(Debug, Clone)]
pub struct Track {
    pub source: PathBuf,
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub source_rate: u32,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub format: Option<AudioFormat>,
    pub cover: Option<Arc<Cover>>,
    pub cue_out: Option<usize>,
    pub stream: Option<Arc<crate::stream::StreamOwner>>,
    pub peaks: Vec<u8>,
}

// [DEC-23]
pub const WAVE_BINS: usize = 800;

// [DEC-24]
pub fn peaks(samples: &[f32], bins: usize) -> Vec<u8> {
    let frames = samples.len() / 2;
    if frames == 0 || bins == 0 {
        return Vec::new();
    }
    let mut out = vec![0u8; bins];
    for (i, f) in samples.chunks_exact(2).enumerate() {
        let b = i * bins / frames;
        let v = (f[0].abs().max(f[1].abs()).min(1.0) * 255.0) as u8;
        if v > out[b] {
            out[b] = v;
        }
    }
    out
}

// [DEC-14]
#[derive(Debug, Clone, PartialEq)]
pub struct AudioFormat {
    pub codec: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub bits: Option<u32>,
    pub kbps: Option<u32>,
}

// [DEC-15]
#[derive(Debug, Clone, PartialEq)]
pub struct Cover {
    pub mime: String,
    pub data: Vec<u8>,
}

impl Track {
    pub fn frames(&self) -> usize {
        match &self.stream {
            Some(s) => s.pcm.frames(),
            None => self.samples.len() / 2,
        }
    }

    // [DEC-19]
    #[inline]
    pub fn frame(&self, pos: usize) -> (f32, f32) {
        match &self.stream {
            Some(s) => s.pcm.frame(pos).unwrap_or((0.0, 0.0)),
            None => match self.samples.get(2 * pos..2 * pos + 2) {
                Some(f) => (f[0], f[1]),
                None => (0.0, 0.0),
            },
        }
    }

    // [DEC-20]
    pub fn audible_end(&self) -> usize {
        let end = match &self.stream {
            Some(s) => s.pcm.audible_end(),
            None => self.cue_out,
        };
        end.filter(|&e| e > 0)
            .unwrap_or_else(|| self.frames())
            .min(self.frames())
    }

    pub fn is_streamed(&self) -> bool {
        self.stream.is_some()
    }

    pub fn has_waveform(&self) -> bool {
        match &self.stream {
            Some(s) => s.pcm.analysed(),
            None => !self.peaks.is_empty(),
        }
    }

    // [DEC-25]
    pub fn waveform(&self) -> Option<Vec<u8>> {
        match &self.stream {
            Some(s) => s.pcm.peaks(),
            None => (!self.peaks.is_empty()).then(|| self.peaks.clone()),
        }
    }

    pub fn duration_secs(&self) -> f64 {
        self.frames() as f64 / self.sample_rate as f64
    }

    pub fn display_name(&self) -> String {
        match (&self.artist, &self.title) {
            (Some(a), Some(t)) => format!("{a} - {t}"),
            (None, Some(t)) => t.clone(),
            _ => self
                .source
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
        }
    }
}

// [DEC-02]
#[derive(Debug)]
pub enum DecodeError {
    Io(std::io::Error),
    Format(String),
    NoAudioTrack,
    UnknownSampleRate,
    Resample(String),
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DecodeError::Io(e) => write!(f, "lecture impossible : {e}"),
            DecodeError::Format(e) => write!(f, "format non pris en charge : {e}"),
            DecodeError::NoAudioTrack => write!(f, "aucune piste audio"),
            DecodeError::UnknownSampleRate => write!(f, "fréquence d'échantillonnage inconnue"),
            DecodeError::Resample(e) => write!(f, "rééchantillonnage : {e}"),
        }
    }
}

impl std::error::Error for DecodeError {}

impl From<std::io::Error> for DecodeError {
    fn from(e: std::io::Error) -> Self {
        DecodeError::Io(e)
    }
}

impl From<SymError> for DecodeError {
    fn from(e: SymError) -> Self {
        match e {
            SymError::IoError(io) => DecodeError::Io(io),
            other => DecodeError::Format(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, Default)]
struct Tags {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    genre: Option<String>,
    year: Option<i32>,
    bpm: Option<f32>,
    cover: Option<Cover>,
    cover_front: bool,
}

// [DEC-03]
fn parse_year(v: &str) -> Option<i32> {
    let digits: String = v.chars().filter(|c| c.is_ascii_digit()).take(4).collect();
    if digits.len() == 4 {
        digits.parse().ok()
    } else {
        None
    }
}

// [DEC-13]
fn parse_bpm(v: &str) -> Option<f32> {
    let n: f32 = v
        .split_whitespace()
        .next()?
        .replace(',', ".")
        .parse()
        .ok()?;
    (20.0..=400.0).contains(&n).then_some(n)
}

// [DEC-04]
fn read_tags(rev: &MetadataRevision, t: &mut Tags) {
    for tag in rev.tags() {
        let v = tag.value.to_string();
        let v = v.trim();
        if v.is_empty() {
            continue;
        }
        match tag.std_key {
            Some(StandardTagKey::TrackTitle) if t.title.is_none() => t.title = Some(v.to_string()),
            Some(StandardTagKey::Artist) if t.artist.is_none() => t.artist = Some(v.to_string()),
            Some(StandardTagKey::AlbumArtist) if t.artist.is_none() => {
                t.artist = Some(v.to_string())
            }
            Some(StandardTagKey::Album) if t.album.is_none() => t.album = Some(v.to_string()),
            Some(StandardTagKey::Genre) if t.genre.is_none() => t.genre = Some(v.to_string()),
            Some(
                StandardTagKey::Date | StandardTagKey::ReleaseDate | StandardTagKey::OriginalDate,
            ) if t.year.is_none() => t.year = parse_year(v),
            Some(StandardTagKey::Bpm) if t.bpm.is_none() => t.bpm = parse_bpm(v),
            _ => {}
        }
    }
    for v in rev.visuals() {
        let front = v.usage == Some(StandardVisualKey::FrontCover);
        if v.data.is_empty()
            || v.data.len() > COVER_MAX_BYTES
            || (t.cover.is_some() && (t.cover_front || !front))
        {
            continue;
        }
        t.cover = Some(Cover {
            mime: v.media_type.clone(),
            data: v.data.to_vec(),
        });
        t.cover_front = front;
    }
}

// [DEC-16]
const COVER_MAX_BYTES: usize = 8 * 1024 * 1024;
const FOLDER_COVERS: &[&str] = &["cover", "folder", "front", "album", "albumart"];

// [DEC-17]
pub fn folder_cover(path: &Path) -> Option<Cover> {
    let dir = path.parent()?;
    let mut best: Option<(usize, PathBuf)> = None;
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let p = entry.path();
        let (Some(stem), Some(ext)) = (
            p.file_stem().and_then(|s| s.to_str()),
            p.extension().and_then(|e| e.to_str()),
        ) else {
            continue;
        };
        if !matches!(
            ext.to_ascii_lowercase().as_str(),
            "jpg" | "jpeg" | "png" | "webp"
        ) {
            continue;
        }
        let stem = stem.to_ascii_lowercase();
        let Some(rank) = FOLDER_COVERS.iter().position(|n| *n == stem) else {
            continue;
        };
        if best.as_ref().is_none_or(|(r, _)| rank < *r) {
            best = Some((rank, p.clone()));
        }
    }
    let (_, p) = best?;
    let len = std::fs::metadata(&p).ok()?.len() as usize;
    if len == 0 || len > COVER_MAX_BYTES {
        return None;
    }
    let mime = match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "webp" => "image/webp",
        _ => "image/jpeg",
    };
    Some(Cover {
        mime: mime.into(),
        data: std::fs::read(&p).ok()?,
    })
}

// [DEC-18]
fn codec_label(params: &symphonia::core::codecs::CodecParameters) -> String {
    if params.codec == symphonia::core::codecs::CODEC_TYPE_OPUS {
        return "Opus".into();
    }
    let name = symphonia::default::get_codecs()
        .get_codec(params.codec)
        .map(|d| d.short_name)
        .unwrap_or("?");
    if name.starts_with("pcm") {
        "PCM".into()
    } else {
        match name {
            "vorbis" => "Vorbis".into(),
            "opus" => "Opus".into(),
            other => other.to_ascii_uppercase(),
        }
    }
}

// [DEC-05]
pub const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "mp2", "m4a", "mp4", "aac", "alac", "flac", "ogg", "oga", "opus", "wav", "aif", "aiff",
    "aifc", "caf", "mka", "mkv", "webm",
];

// [DEC-06]
pub fn is_audio_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

// [DEC-07]
#[derive(Debug, Clone)]
pub struct TrackInfo {
    pub path: PathBuf,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub year: Option<i32>,
    pub bpm: Option<f32>,
    pub duration_secs: Option<f64>,
    pub sample_rate: Option<u32>,
}

impl TrackInfo {
    pub fn display_title(&self) -> String {
        self.title.clone().unwrap_or_else(|| {
            self.path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
    }
}

// [DEC-08]
fn open(path: &Path) -> Result<symphonia::core::probe::ProbeResult, DecodeError> {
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

// [DEC-09]
fn collect_tags(probed: &mut symphonia::core::probe::ProbeResult) -> Tags {
    let mut t = Tags::default();
    if let Some(meta) = probed.metadata.get() {
        if let Some(rev) = meta.current() {
            read_tags(rev, &mut t);
        }
    }
    if let Some(rev) = probed.format.metadata().current() {
        read_tags(rev, &mut t);
    }
    t
}

// [DEC-10]
pub fn probe_file(path: &Path) -> Result<TrackInfo, DecodeError> {
    let mut probed = open(path)?;
    let tags = collect_tags(&mut probed);
    let track = probed
        .format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or(DecodeError::NoAudioTrack)?;
    let params = &track.codec_params;
    if params.codec != symphonia::core::codecs::CODEC_TYPE_OPUS {
        symphonia::default::get_codecs().make(params, &DecoderOptions::default())?;
    }
    let duration_secs = match (params.n_frames, params.sample_rate) {
        (Some(n), Some(r)) if r > 0 => Some(n as f64 / r as f64),
        _ => None,
    };
    Ok(TrackInfo {
        path: path.to_path_buf(),
        title: tags.title,
        artist: tags.artist,
        album: tags.album,
        genre: tags.genre,
        year: tags.year,
        bpm: tags.bpm,
        duration_secs,
        sample_rate: params.sample_rate,
    })
}

// [DEC-11]
pub fn decode_file(path: &Path, target_rate: u32) -> Result<Track, DecodeError> {
    let mut probed = open(path)?;
    let Tags {
        title,
        artist,
        cover,
        ..
    } = collect_tags(&mut probed);
    let mut format = probed.format;

    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or(DecodeError::NoAudioTrack)?;
    let track_id = track.id;
    let is_opus = track.codec_params.codec == symphonia::core::codecs::CODEC_TYPE_OPUS;
    let source_rate = if is_opus {
        48_000
    } else {
        track
            .codec_params
            .sample_rate
            .ok_or(DecodeError::UnknownSampleRate)?
    };

    let codec = codec_label(&track.codec_params);
    let mut bits = track.codec_params.bits_per_sample;
    let mut source_channels = track
        .codec_params
        .channels
        .map(|c| c.count() as u16)
        .unwrap_or(0);
    let mut samples: Vec<f32> = Vec::new();
    if is_opus {
        drop(format);
        samples = crate::stream::decode_all(path)?.0;
        return finish_track(
            path,
            samples,
            source_rate,
            target_rate,
            AudioFormat {
                codec,
                sample_rate: source_rate,
                channels: source_channels,
                bits: None,
                kbps: None,
            },
            title,
            artist,
            cover,
        );
    }
    let mut decoder =
        symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())?;
    if let Some(n) = track.codec_params.n_frames {
        samples.reserve(n as usize * 2);
    }

    let mut buf: Option<SampleBuffer<f32>> = None;
    let mut buf_frames = 0usize;

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(SymError::ResetRequired) => break,
            Err(e) => return Err(e.into()),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymError::DecodeError(_)) => continue,
            Err(e) => return Err(e.into()),
        };

        let spec = *decoded.spec();
        let channels = spec.channels.count();
        if source_channels == 0 {
            source_channels = channels as u16;
        }
        let frames = decoded.frames();
        if frames == 0 || channels == 0 {
            continue;
        }
        if buf.is_none() || buf_frames < decoded.capacity() {
            buf_frames = decoded.capacity();
            buf = Some(SampleBuffer::new(buf_frames as u64, spec));
        }
        let sb = buf.as_mut().expect("buffer");
        sb.copy_interleaved_ref(decoded);
        let data = sb.samples();

        if channels == 1 {
            for &s in &data[..frames] {
                samples.push(s);
                samples.push(s);
            }
        } else {
            for f in 0..frames {
                let base = f * channels;
                samples.push(data[base]);
                samples.push(data[base + 1]);
            }
        }
    }

    let source_secs = samples.len() as f64 / 2.0 / source_rate as f64;
    let kbps = std::fs::metadata(path)
        .ok()
        .filter(|_| source_secs > 0.1)
        .map(|m| {
            let embedded = cover.as_ref().map_or(0, |c| c.data.len() as u64);
            (m.len().saturating_sub(embedded) as f64 * 8.0 / source_secs / 1000.0).round() as u32
        });
    if bits.is_none() {
        bits = decoder.codec_params().bits_per_sample;
    }
    let lossless = matches!(codec.as_str(), "PCM" | "FLAC" | "ALAC" | "WAVPACK");
    let format_info = AudioFormat {
        codec,
        sample_rate: source_rate,
        channels: source_channels,
        bits: bits.filter(|_| lossless),
        kbps,
    };
    finish_track(
        path,
        samples,
        source_rate,
        target_rate,
        format_info,
        title,
        artist,
        cover,
    )
}

// [DEC-21]
#[allow(clippy::too_many_arguments)]
fn finish_track(
    path: &Path,
    samples: Vec<f32>,
    source_rate: u32,
    target_rate: u32,
    format_info: AudioFormat,
    title: Option<String>,
    artist: Option<String>,
    cover: Option<Cover>,
) -> Result<Track, DecodeError> {
    let cover = cover.or_else(|| folder_cover(path)).map(Arc::new);
    let samples = if source_rate != target_rate {
        resample::resample_stereo(&samples, source_rate, target_rate)
            .map_err(DecodeError::Resample)?
    } else {
        samples
    };
    let cue_out = Some(crate::stream::audible_end(&samples));
    let peaks = peaks(&samples, WAVE_BINS);
    Ok(Track {
        source: path.to_path_buf(),
        samples,
        sample_rate: target_rate,
        source_rate,
        title,
        artist,
        format: Some(format_info),
        cover,
        cue_out,
        stream: None,
        peaks,
    })
}

// [DEC-22]
pub fn load_track(
    path: &Path,
    target_rate: u32,
    normalize: Option<f32>,
) -> Result<Track, DecodeError> {
    let long =
        crate::stream::estimate_secs(path).is_some_and(|s| s >= crate::stream::STREAM_MIN_SECS);
    if !long {
        let mut t = decode_file(path, target_rate)?;
        if let Some(target) = normalize {
            crate::dsp::normalize_track(&mut t.samples, target_rate as f32, target);
        }
        return Ok(t);
    }
    let mut probed = open(path)?;
    let Tags {
        title,
        artist,
        cover,
        ..
    } = collect_tags(&mut probed);
    let params = probed
        .format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or(DecodeError::NoAudioTrack)?
        .codec_params
        .clone();
    drop(probed);
    let s = crate::stream::open_stream(path, target_rate, normalize)?;
    let codec = codec_label(&params);
    let secs = s.owner.pcm.frames() as f64 / f64::from(target_rate);
    let kbps = std::fs::metadata(path)
        .ok()
        .filter(|_| secs > 0.1)
        .map(|m| {
            let embedded = cover.as_ref().map_or(0, |c| c.data.len() as u64);
            (m.len().saturating_sub(embedded) as f64 * 8.0 / secs / 1000.0).round() as u32
        });
    let lossless = matches!(codec.as_str(), "PCM" | "FLAC" | "ALAC" | "WAVPACK");
    let format_info = AudioFormat {
        codec,
        sample_rate: s.source_rate,
        channels: params.channels.map_or(2, |c| c.count() as u16),
        bits: params.bits_per_sample.filter(|_| lossless),
        kbps,
    };
    Ok(Track {
        source: path.to_path_buf(),
        samples: Vec::new(),
        sample_rate: target_rate,
        source_rate: s.source_rate,
        title,
        artist,
        format: Some(format_info),
        cover: cover.or_else(|| folder_cover(path)).map(Arc::new),
        cue_out: None,
        stream: Some(s.owner),
        peaks: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peaks_keep_the_loudest_sample_of_each_bin() {
        let mut s = vec![0.0f32; 400];
        s[10] = 0.5;
        s[399] = -1.0;
        let p = peaks(&s, 4);
        assert_eq!(p, vec![127, 0, 0, 255]);
        assert!(peaks(&[], 4).is_empty());
    }
}
