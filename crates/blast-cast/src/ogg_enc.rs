use std::io::Write;
use std::num::{NonZeroU32, NonZeroU8};
use std::sync::{Arc, Mutex};

use ogg::writing::{PacketWriteEndInfo, PacketWriter};
use rubato::{FftFixedOut, Resampler};
use vorbis_rs::{VorbisBitrateManagementStrategy, VorbisEncoder, VorbisEncoderBuilder};

use crate::encoder::StreamEncoder;

// [OGG-01]
const VENDOR: &str = concat!("BLAST Broadcaster ", env!("CARGO_PKG_VERSION"));
const OPUS_RATE: u32 = 48_000;
const OPUS_FRAME: usize = 960;
const PACKETS_PER_PAGE: u32 = 5;

// [OGG-02]
#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Vec<u8>>>);

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut v) = self.0.lock() {
            v.extend_from_slice(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Sink {
    fn drain_into(&self, out: &mut Vec<u8>) {
        if let Ok(mut v) = self.0.lock() {
            out.append(&mut v);
        }
    }
}

// [OGG-03]
pub fn song_tags(song: &str) -> Vec<(&'static str, String)> {
    let clean: String = song.chars().filter(|c| !c.is_control()).take(512).collect();
    let clean = clean.trim();
    if clean.is_empty() {
        return Vec::new();
    }
    match clean.split_once(" - ") {
        Some((a, t)) if !a.trim().is_empty() && !t.trim().is_empty() => vec![
            ("ARTIST", a.trim().to_string()),
            ("TITLE", t.trim().to_string()),
        ],
        _ => vec![("TITLE", clean.to_string())],
    }
}

// [OGG-04]
fn next_serial(serial: &mut u32) -> u32 {
    *serial = serial.wrapping_mul(1_103_515_245).wrapping_add(12_345) | 1;
    *serial
}

fn time_seed() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0x5eed, |d| d.subsec_nanos() ^ d.as_secs() as u32)
}

// [OGG-05]
fn split(interleaved: &[f32], mono: bool, planar: &mut [Vec<f32>]) {
    let frames = interleaved.as_chunks::<2>().0;
    if mono {
        planar[0].extend(frames.iter().map(|[l, r]| (l + r) * 0.5));
    } else {
        planar[0].extend(frames.iter().map(|[l, _]| *l));
        planar[1].extend(frames.iter().map(|[_, r]| *r));
    }
}

// [OGG-06]
pub struct VorbisStream {
    enc: Option<VorbisEncoder<Sink>>,
    sink: Sink,
    rate: u32,
    channels: u8,
    kbps: u32,
    serial: u32,
    planar: Vec<Vec<f32>>,
    out: Vec<u8>,
}

impl VorbisStream {
    pub fn new(rate: u32, kbps: u32, mono: bool, song: &str) -> Result<Self, String> {
        let channels = if mono { 1 } else { 2 };
        let mut s = Self {
            enc: None,
            sink: Sink::default(),
            rate,
            channels,
            kbps,
            serial: time_seed(),
            planar: vec![Vec::new(); channels as usize],
            out: Vec::new(),
        };
        s.enc = Some(s.build(song)?);
        Ok(s)
    }

    fn build(&mut self, song: &str) -> Result<VorbisEncoder<Sink>, String> {
        let rate = NonZeroU32::new(self.rate).ok_or("fréquence nulle")?;
        let ch = NonZeroU8::new(self.channels).ok_or("aucun canal")?;
        let bits = NonZeroU32::new(self.kbps * 1000).ok_or("débit nul")?;
        let serial = next_serial(&mut self.serial) as i32;
        let mut b = VorbisEncoderBuilder::new_with_serial(rate, ch, self.sink.clone(), serial);
        b.bitrate_management_strategy(VorbisBitrateManagementStrategy::Abr {
            average_bitrate: bits,
        })
        .minimum_page_data_size(Some(4096));
        let tag = |e| format!("étiquette Vorbis : {e}");
        b.comment_tag("ENCODER", VENDOR).map_err(tag)?;
        for (k, v) in song_tags(song) {
            b.comment_tag(k, v).map_err(tag)?;
        }
        b.build().map_err(|e| {
            format!(
                "Vorbis ne sait pas encoder {} kb/s en {} à {} Hz ({e})",
                self.kbps,
                if self.channels == 1 {
                    "mono"
                } else {
                    "stéréo"
                },
                self.rate
            )
        })
    }
}

impl StreamEncoder for VorbisStream {
    fn encode(&mut self, interleaved: &[f32]) -> Result<&[u8], String> {
        self.out.clear();
        self.planar.iter_mut().for_each(Vec::clear);
        split(interleaved, self.channels == 1, &mut self.planar);
        if let Some(enc) = self.enc.as_mut() {
            if !self.planar[0].is_empty() {
                enc.encode_audio_block(&self.planar)
                    .map_err(|e| format!("encodage Vorbis : {e}"))?;
            }
        }
        self.sink.drain_into(&mut self.out);
        Ok(&self.out)
    }

    fn set_song(&mut self, song: &str) -> Result<&[u8], String> {
        self.out.clear();
        if let Some(enc) = self.enc.take() {
            enc.finish()
                .map_err(|e| format!("fin du flux Vorbis : {e}"))?;
        }
        self.enc = Some(self.build(song)?);
        self.sink.drain_into(&mut self.out);
        Ok(&self.out)
    }

    fn in_band_metadata(&self) -> bool {
        true
    }
}

// [OGG-07]
pub fn opus_head(channels: u8, pre_skip: u16, input_rate: u32) -> Vec<u8> {
    let mut h = b"OpusHead".to_vec();
    h.push(1);
    h.push(channels);
    h.extend_from_slice(&pre_skip.to_le_bytes());
    h.extend_from_slice(&input_rate.to_le_bytes());
    h.extend_from_slice(&0i16.to_le_bytes());
    h.push(0);
    h
}

// [OGG-08]
pub fn opus_tags(song: &str) -> Vec<u8> {
    let mut t = b"OpusTags".to_vec();
    t.extend_from_slice(&(VENDOR.len() as u32).to_le_bytes());
    t.extend_from_slice(VENDOR.as_bytes());
    let tags = song_tags(song);
    t.extend_from_slice(&(tags.len() as u32).to_le_bytes());
    for (k, v) in tags {
        let c = format!("{k}={v}");
        t.extend_from_slice(&(c.len() as u32).to_le_bytes());
        t.extend_from_slice(c.as_bytes());
    }
    t
}

// [OGG-09]
pub struct OpusStream {
    enc: opus::Encoder,
    resampler: Option<FftFixedOut<f32>>,
    writer: PacketWriter<'static, Sink>,
    sink: Sink,
    channels: u8,
    input_rate: u32,
    pre_skip: u16,
    serial: u32,
    seed: u32,
    granule: u64,
    in_page: u32,
    restart: Option<String>,
    fifo: Vec<Vec<f32>>,
    frame: Vec<f32>,
    packet: Vec<u8>,
    planar: Vec<Vec<f32>>,
    out: Vec<u8>,
}

impl OpusStream {
    pub fn new(rate: u32, kbps: u32, mono: bool, song: &str) -> Result<Self, String> {
        let channels: u8 = if mono { 1 } else { 2 };
        let mut enc = opus::Encoder::new(
            OPUS_RATE,
            if mono {
                opus::Channels::Mono
            } else {
                opus::Channels::Stereo
            },
            opus::Application::Audio,
        )
        .map_err(|e| format!("encodeur Opus : {e}"))?;
        enc.set_bitrate(opus::Bitrate::Bits((kbps * 1000) as i32))
            .map_err(|e| format!("débit Opus {kbps} kb/s : {e}"))?;
        let pre_skip = enc.get_lookahead().unwrap_or(312).clamp(0, u16::MAX as i32) as u16;
        let resampler = if rate == OPUS_RATE {
            None
        } else {
            Some(
                FftFixedOut::<f32>::new(
                    rate as usize,
                    OPUS_RATE as usize,
                    OPUS_FRAME,
                    1,
                    channels as usize,
                )
                .map_err(|e| format!("rééchantillonnage {rate} → 48000 Hz : {e}"))?,
            )
        };
        let sink = Sink::default();
        let mut s = Self {
            enc,
            resampler,
            writer: PacketWriter::new(sink.clone()),
            sink,
            channels,
            input_rate: rate,
            pre_skip,
            serial: 0,
            seed: time_seed(),
            granule: 0,
            in_page: 0,
            restart: None,
            fifo: vec![Vec::new(); channels as usize],
            frame: vec![0.0; OPUS_FRAME * channels as usize],
            packet: vec![0u8; 4000],
            planar: vec![Vec::new(); channels as usize],
            out: Vec::new(),
        };
        s.start_stream(song)?;
        Ok(s)
    }

    fn start_stream(&mut self, song: &str) -> Result<(), String> {
        self.serial = next_serial(&mut self.seed);
        self.granule = u64::from(self.pre_skip);
        self.in_page = 0;
        let io = |e: std::io::Error| format!("flux Ogg : {e}");
        self.writer
            .write_packet(
                opus_head(self.channels, self.pre_skip, self.input_rate),
                self.serial,
                PacketWriteEndInfo::EndPage,
                0,
            )
            .map_err(io)?;
        self.writer
            .write_packet(opus_tags(song), self.serial, PacketWriteEndInfo::EndPage, 0)
            .map_err(io)
    }

    fn input_needed(&self) -> usize {
        self.resampler
            .as_ref()
            .map_or(OPUS_FRAME, |r| r.input_frames_next())
    }

    fn encode_frame(&mut self) -> Result<(), String> {
        let need = self.input_needed();
        let ch = self.channels as usize;
        match self.resampler.as_mut() {
            Some(r) => {
                let block: Vec<&[f32]> = self.fifo.iter().map(|c| &c[..need]).collect();
                let res = r
                    .process(&block, None)
                    .map_err(|e| format!("rééchantillonnage : {e}"))?;
                for (c, data) in res.iter().enumerate() {
                    for (i, s) in data.iter().take(OPUS_FRAME).enumerate() {
                        self.frame[i * ch + c] = *s;
                    }
                }
            }
            None => {
                for c in 0..ch {
                    for i in 0..OPUS_FRAME {
                        self.frame[i * ch + c] = self.fifo[c][i];
                    }
                }
            }
        }
        self.fifo.iter_mut().for_each(|c| {
            c.drain(..need);
        });
        let n = self
            .enc
            .encode_float(&self.frame, &mut self.packet)
            .map_err(|e| format!("encodage Opus : {e}"))?;
        self.granule += OPUS_FRAME as u64;
        self.in_page += 1;
        let restart = self.restart.take();
        let end = if restart.is_some() {
            PacketWriteEndInfo::EndStream
        } else if self.in_page >= PACKETS_PER_PAGE {
            self.in_page = 0;
            PacketWriteEndInfo::EndPage
        } else {
            PacketWriteEndInfo::NormalPacket
        };
        self.writer
            .write_packet(self.packet[..n].to_vec(), self.serial, end, self.granule)
            .map_err(|e| format!("flux Ogg : {e}"))?;
        if let Some(song) = restart {
            let _ = self.enc.reset_state();
            self.start_stream(&song)?;
        }
        Ok(())
    }
}

impl StreamEncoder for OpusStream {
    fn encode(&mut self, interleaved: &[f32]) -> Result<&[u8], String> {
        self.out.clear();
        self.planar.iter_mut().for_each(Vec::clear);
        split(interleaved, self.channels == 1, &mut self.planar);
        for (f, p) in self.fifo.iter_mut().zip(&self.planar) {
            f.extend_from_slice(p);
        }
        while self.fifo[0].len() >= self.input_needed() {
            self.encode_frame()?;
        }
        self.sink.drain_into(&mut self.out);
        Ok(&self.out)
    }

    fn set_song(&mut self, song: &str) -> Result<&[u8], String> {
        self.restart = Some(song.to_string());
        self.out.clear();
        Ok(&self.out)
    }

    fn in_band_metadata(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(frames: usize, rate: u32) -> Vec<f32> {
        (0..frames)
            .flat_map(|i| {
                let s = (2.0 * std::f32::consts::PI * 440.0 * i as f32 / rate as f32).sin() * 0.3;
                [s, s]
            })
            .collect()
    }

    fn pages(data: &[u8]) -> Vec<(u8, u32, u64)> {
        let mut r = ogg::reading::PacketReader::new(std::io::Cursor::new(data.to_vec()));
        let mut out = Vec::new();
        while let Ok(Some(p)) = r.read_packet() {
            out.push((
                p.data.first().copied().unwrap_or(0),
                p.stream_serial(),
                p.absgp_page(),
            ));
        }
        out
    }

    #[test]
    fn song_tags_split_artist_and_title() {
        assert_eq!(
            song_tags("D-Goth - Void Relay"),
            vec![
                ("ARTIST", "D-Goth".to_string()),
                ("TITLE", "Void Relay".to_string())
            ]
        );
        assert_eq!(song_tags("Météo\n"), vec![("TITLE", "Météo".to_string())]);
        assert!(song_tags("  ").is_empty());
    }

    #[test]
    fn opus_headers_follow_rfc7845() {
        let h = opus_head(2, 312, 44_100);
        assert_eq!(&h[..8], b"OpusHead");
        assert_eq!(h.len(), 19);
        assert_eq!(u16::from_le_bytes([h[10], h[11]]), 312);
        assert_eq!(u32::from_le_bytes([h[12], h[13], h[14], h[15]]), 44_100);
        let t = opus_tags("A - B");
        assert_eq!(&t[..8], b"OpusTags");
        assert!(t.windows(8).any(|w| w == b"ARTIST=A"));
    }

    #[test]
    fn opus_stream_resamples_and_chains_on_new_song() {
        for (rate, mono) in [(44_100, false), (48_000, true)] {
            let mut enc = OpusStream::new(rate, 96, mono, "A - Un").unwrap();
            let mut total = Vec::new();
            let pcm = sine(rate as usize, rate);
            for (i, chunk) in pcm.chunks(2048).enumerate() {
                if i == 10 {
                    total.extend_from_slice(enc.set_song("B - Deux").unwrap());
                }
                total.extend_from_slice(enc.encode(chunk).unwrap());
            }
            assert!(total.starts_with(b"OggS"));
            let p = pages(&total);
            let serials: std::collections::BTreeSet<u32> = p.iter().map(|x| x.1).collect();
            assert_eq!(serials.len(), 2, "deux flux chaînés");
            assert_eq!(
                p.iter().filter(|x| x.0 == b'O').count(),
                4,
                "OpusHead + OpusTags par flux"
            );
            let audio = p.iter().filter(|x| x.0 != b'O').count();
            assert!(audio > 40, "{audio} paquets pour 1 s à 20 ms");
        }
    }

    #[test]
    fn vorbis_stream_encodes_and_chains() {
        let mut enc = VorbisStream::new(44_100, 128, false, "A - Un").unwrap();
        let mut total = Vec::new();
        let pcm = sine(44_100, 44_100);
        for (i, chunk) in pcm.chunks(2048).enumerate() {
            if i == 10 {
                total.extend_from_slice(enc.set_song("B - Deux").unwrap());
            }
            total.extend_from_slice(enc.encode(chunk).unwrap());
        }
        total.extend_from_slice(enc.set_song("C").unwrap());
        assert!(total.starts_with(b"OggS"));
        let serials: std::collections::BTreeSet<u32> = pages(&total).iter().map(|x| x.1).collect();
        assert_eq!(serials.len(), 3);
        assert!(total.windows(10).any(|w| w == b"TITLE=Deux"));
        assert!(VorbisStream::new(44_100, 8, false, "").is_err());
    }
}
