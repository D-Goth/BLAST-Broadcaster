use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use blast_core::{decode_file, Command, Track, VOICE_BASE};
use blast_library::{scheduled, Kind};
use chrono::{Datelike, Local, Timelike};
use crossbeam_channel::Sender;

use super::commands::Deck;
use super::{Controller, Work};
use crate::config::VoiceTrackSettings;
use crate::journal;
use crate::playlist::{self, Entry};

// [VTR-01]
const HOUR_WINDOW: Duration = Duration::from_secs(30);
// [VTR-02]
const HOUR_FIT_WINDOW: f64 = 1200.0;
// [VTR-03]
const MIN_VOICE_SECS: f64 = 0.5;
// [VTR-04]
const HOUR_PAD: u16 = VOICE_BASE + 1;

// [VTR-05]
pub fn is_voice(path: &Path) -> bool {
    path.parent()
        .and_then(|p| p.file_name())
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("VOIX"))
}

// [VTR-06]
pub struct Recording {
    stop: Arc<AtomicBool>,
    keep: Arc<AtomicBool>,
    pub started: Instant,
}

// [VTR-07]
pub struct ActiveVoice {
    started: Instant,
    secs: f64,
    next_started: bool,
}

// [VTR-08]
#[derive(Default)]
pub struct HourState {
    key: Option<(u32, u32)>,
    deadline: Option<Instant>,
    air_at_cut: usize,
    jingle: Option<(String, Arc<Track>)>,
    jingle_wanted: Option<String>,
}

// [VTR-09]
pub struct VoiceTrackState {
    pub settings: VoiceTrackSettings,
    pub default_dir: PathBuf,
    pub recording: Option<Recording>,
    armed: Option<(u64, Arc<Track>)>,
    decoding: Option<u64>,
    active: Option<ActiveVoice>,
    pub(super) held: bool,
    hour: HourState,
}

impl VoiceTrackState {
    pub fn new(settings: VoiceTrackSettings, default_dir: PathBuf) -> Self {
        Self {
            settings,
            default_dir,
            recording: None,
            armed: None,
            decoding: None,
            active: None,
            held: false,
            hour: HourState::default(),
        }
    }

    pub fn dir(&self) -> PathBuf {
        match self.settings.dir.as_deref().map(PathBuf::from) {
            Some(d) if is_voice(&d.join("x")) => d,
            Some(d) => d.join("VOIX"),
            None => self.default_dir.clone(),
        }
    }

    pub fn talking(&self) -> bool {
        self.active.is_some()
    }
}

// [VTR-10]
struct Wav {
    out: BufWriter<File>,
    frames: u32,
}

impl Wav {
    fn create(path: &Path, rate: u32) -> std::io::Result<Self> {
        let mut out = BufWriter::new(File::create(path)?);
        out.write_all(b"RIFF\0\0\0\0WAVEfmt ")?;
        out.write_all(&16u32.to_le_bytes())?;
        out.write_all(&1u16.to_le_bytes())?;
        out.write_all(&1u16.to_le_bytes())?;
        out.write_all(&rate.to_le_bytes())?;
        out.write_all(&(rate * 2).to_le_bytes())?;
        out.write_all(&2u16.to_le_bytes())?;
        out.write_all(&16u16.to_le_bytes())?;
        out.write_all(b"data\0\0\0\0")?;
        Ok(Self { out, frames: 0 })
    }

    fn write(&mut self, samples: &[f32]) -> std::io::Result<()> {
        for s in samples {
            let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            self.out.write_all(&v.to_le_bytes())?;
        }
        self.frames += samples.len() as u32;
        Ok(())
    }

    fn finish(mut self) -> std::io::Result<u32> {
        let data = self.frames * 2;
        self.out.flush()?;
        let mut f = self.out.into_inner().map_err(|e| e.into_error())?;
        f.seek(SeekFrom::Start(4))?;
        f.write_all(&(36 + data).to_le_bytes())?;
        f.seek(SeekFrom::Start(40))?;
        f.write_all(&data.to_le_bytes())?;
        Ok(self.frames)
    }
}

// [VTR-11]
fn record(
    ring: Arc<Mutex<blast_core::rtrb::Consumer<f32>>>,
    path: PathBuf,
    rate: u32,
    stop: Arc<AtomicBool>,
    keep: Arc<AtomicBool>,
    tx: Sender<Work>,
) {
    let result = (|| -> Result<f64, String> {
        let mut rx = ring.lock().map_err(|_| "micro indisponible".to_string())?;
        let mut wav = Wav::create(&path, rate).map_err(|e| e.to_string())?;
        let drain =
            |rx: &mut blast_core::rtrb::Consumer<f32>, wav: &mut Wav| -> Result<(), String> {
                let n = rx.slots();
                if n == 0 {
                    return Ok(());
                }
                let chunk = rx.read_chunk(n).map_err(|e| e.to_string())?;
                let (a, b) = chunk.as_slices();
                wav.write(a)
                    .and_then(|_| wav.write(b))
                    .map_err(|e| e.to_string())?;
                chunk.commit_all();
                Ok(())
            };
        while !stop.load(Ordering::Acquire) {
            thread::sleep(Duration::from_millis(20));
            drain(&mut rx, &mut wav)?;
        }
        thread::sleep(Duration::from_millis(60));
        drain(&mut rx, &mut wav)?;
        let frames = wav.finish().map_err(|e| e.to_string())?;
        Ok(frames as f64 / rate as f64)
    })();
    let keep = keep.load(Ordering::Acquire);
    let _ = tx.send(Work::VoiceRecorded { path, keep, result });
}

impl Controller {
    // [VTR-12]
    pub(super) fn apply_voicetrack(&mut self, settings: VoiceTrackSettings) {
        self.vt.settings = settings;
    }

    // [VTR-13]
    pub(super) fn voice_record_start(&mut self) {
        if self.vt.recording.is_some() {
            return;
        }
        let Some(ring) = self.engine.as_ref().and_then(|e| e.mic_recorder()) else {
            self.notice(
                "warn",
                "Aucun micro disponible : vérifie Réglages → Audio, puis redémarre BLAST.",
            );
            return;
        };
        let dir = self.vt.dir();
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.notice(
                "error",
                format!("Dossier des voix {} impossible : {e}", dir.display()),
            );
            return;
        }
        let path = dir.join(format!("voix-{}.wav", Local::now().format("%Y%m%d-%H%M%S")));
        let stop = Arc::new(AtomicBool::new(false));
        let keep = Arc::new(AtomicBool::new(true));
        let (s, k, tx, rate) = (
            stop.clone(),
            keep.clone(),
            self.work_tx.clone(),
            self.sample_rate,
        );
        let spawned = thread::Builder::new()
            .name("blast-voix".into())
            .spawn(move || record(ring, path, rate, s, k, tx));
        if let Err(e) = spawned {
            self.notice("error", format!("Enregistrement impossible : {e}"));
            return;
        }
        self.send(Command::SetMicRecord(true));
        self.vt.recording = Some(Recording {
            stop,
            keep,
            started: Instant::now(),
        });
        self.emit_state();
    }

    // [VTR-14]
    pub(super) fn voice_record_stop(&mut self, keep: bool) {
        let Some(rec) = self.vt.recording.take() else {
            return;
        };
        self.send(Command::SetMicRecord(false));
        rec.keep.store(keep, Ordering::Release);
        rec.stop.store(true, Ordering::Release);
        self.emit_state();
    }

    // [VTR-15]
    pub(super) fn on_voice_recorded(
        &mut self,
        path: PathBuf,
        keep: bool,
        result: Result<f64, String>,
    ) {
        match result {
            Err(e) => {
                let _ = std::fs::remove_file(&path);
                self.notice("error", format!("Enregistrement de la voix raté : {e}"));
            }
            Ok(secs) if !keep || secs < MIN_VOICE_SECS => {
                let _ = std::fs::remove_file(&path);
                if keep {
                    self.notice("warn", "Voix trop courte : rien n'a été ajouté.");
                }
            }
            Ok(secs) => {
                let mut entry = playlist::make_entry(&path, &self.categories);
                entry.title = format!("Voix {}", Local::now().format("%H:%M"));
                entry.artist = String::new();
                entry.kind = Kind::Jingle;
                entry.slot = None;
                entry.duration = Some(secs);
                self.upnext.insert(vec![entry], Some(0));
                journal::info(format!(
                    "voix enregistrée : {} ({secs:.1} s)",
                    path.display()
                ));
                self.emit_playlist();
            }
        }
    }

    // [VTR-16]
    pub(super) fn on_voice_decoded(&mut self, id: u64, result: Result<Track, String>) {
        if self.vt.decoding == Some(id) {
            self.vt.decoding = None;
        }
        match result {
            Ok(t) => self.vt.armed = Some((id, Arc::new(t))),
            Err(e) => {
                self.upnext.remove(id);
                self.notice("error", format!("Voix illisible, retirée : {e}"));
                self.emit_playlist();
            }
        }
    }

    // [VTR-17]
    fn air_remaining(&self) -> Option<f64> {
        let d = &self.decks[self.on_air_side()];
        if !d.is_playing() {
            return None;
        }
        let end = d
            .meta
            .track
            .as_ref()
            .filter(|(_, t)| t.frames() > 0)
            .map_or(1.0, |(_, t)| t.audible_end() as f64 / t.frames() as f64);
        let left = d.status.frames as f64 * end - d.status.position as f64;
        Some(left.max(0.0) / self.sample_rate as f64)
    }

    fn decode_async(
        &self,
        path: PathBuf,
        done: impl FnOnce(Result<Track, String>) -> Work + Send + 'static,
    ) {
        let tx = self.work_tx.clone();
        let rate = self.sample_rate;
        let _ = thread::Builder::new()
            .name("blast-voix-decode".into())
            .spawn(move || {
                let r = decode_file(&path, rate).map_err(|e| e.to_string());
                let _ = tx.send(done(r));
            });
    }

    // [VTR-18]
    pub(super) fn voice_tick(&mut self) {
        let head = self
            .upnext
            .entries()
            .first()
            .filter(|e| e.error.is_none() && is_voice(&e.path))
            .map(|e| (e.id, e.path.clone()));
        if let Some(a) = self.vt.active.as_mut() {
            let el = a.started.elapsed().as_secs_f64();
            let start_next =
                !a.next_started && el >= (a.secs - self.vt.settings.next_s as f64).max(0.0);
            if start_next {
                a.next_started = true;
            }
            if el >= a.secs + 0.5 {
                self.vt.active = None;
            }
            if start_next {
                self.start_after_voice();
            }
        }
        let want_hold = self.automix
            && (head.is_some() || self.vt.active.as_ref().is_some_and(|a| !a.next_started));
        if want_hold != self.vt.held {
            self.vt.held = want_hold;
            self.send(Command::HoldAutomix(want_hold));
        }
        let Some((id, path)) = head else {
            return;
        };
        if !self.automix || self.vt.active.is_some() {
            return;
        }
        if self.vt.armed.as_ref().map(|(a, _)| *a) != Some(id) {
            if self.vt.decoding != Some(id) {
                self.vt.decoding = Some(id);
                self.vt.armed = None;
                self.decode_async(path, move |result| Work::VoiceDecoded { id, result });
            }
            return;
        }
        let due = self
            .air_remaining()
            .is_none_or(|r| r <= self.vt.settings.lead_s as f64);
        if !due {
            return;
        }
        let Some((_, track)) = self.vt.armed.take() else {
            return;
        };
        let secs = track.frames() as f64 / self.sample_rate as f64;
        self.upnext.remove(id);
        self.send(Command::PlaySfx {
            pad: VOICE_BASE,
            track,
            looped: false,
        });
        self.vt.active = Some(ActiveVoice {
            started: Instant::now(),
            secs,
            next_started: false,
        });
        journal::info(format!("voix à l'antenne ({secs:.1} s)"));
        self.emit_playlist();
    }

    // [VTR-19]
    fn start_after_voice(&mut self) {
        let other = Deck::from_index(1 - self.on_air_side());
        if self.is_playing(self.on_air_side()) {
            self.fade_or_fetch(other);
        } else {
            self.play_now(other);
        }
    }

    // [VTR-20]
    fn play_now(&mut self, deck: Deck) {
        let side = &self.decks[deck.index()];
        if side.is_ready() && !side.is_playing() {
            if side.meta.finished {
                self.decks[deck.index()].meta.finished = false;
                self.send(Command::Stop(deck.id()));
            }
            self.crossfader = deck.id().crossfader_side();
            self.send(Command::SetCrossfader(self.crossfader));
            self.send(Command::Play(deck.id()));
        } else if side.meta.loading.is_none() {
            if let Some(e) = self.take_next_auto() {
                self.request_load(deck, e, true);
                self.emit_playlist();
            }
        } else {
            self.pending_fade = Some(deck);
        }
    }

    // [VTR-21]
    pub(super) fn hour_tick(&mut self) {
        let now = Local::now();
        let key = (now.weekday().num_days_from_monday(), now.hour());
        if self.vt.hour.key != Some(key) {
            let first = self.vt.hour.key.is_none();
            self.vt.hour.key = Some(key);
            let jingle = scheduled(&self.rot.rotation, key.0 as usize, key.1 as usize)
                .and_then(|s| s.on_hour().map(String::from));
            if let (false, true, Some(j)) = (first, self.automix, jingle) {
                self.start_hour_cut(j);
            }
        }
        let Some(deadline) = self.vt.hour.deadline else {
            return;
        };
        let cut = self.vt.hour.air_at_cut;
        if self.on_air_side() != cut || !self.is_playing(cut) {
            if self.is_playing(self.on_air_side()) {
                self.vt.hour.deadline = None;
                self.play_hour_jingle();
            } else if Instant::now() >= deadline + HOUR_WINDOW {
                self.vt.hour.deadline = None;
            }
        } else if Instant::now() >= deadline {
            self.vt.hour.deadline = None;
            journal::info("heure pile : le titre déborde, fondu vers la nouvelle heure");
            self.fade_or_fetch(Deck::from_index(1 - cut));
            self.play_hour_jingle();
        }
    }

    // [VTR-22]
    fn start_hour_cut(&mut self, jingle: String) {
        let stale: Vec<u64> = self
            .upnext
            .entries()
            .iter()
            .filter(|e| e.slot.is_some() && !is_voice(&e.path))
            .map(|e| e.id)
            .collect();
        for id in stale {
            self.upnext.remove(id);
        }
        let air = self.on_air_side();
        let idle = 1 - air;
        let side = &self.decks[idle];
        if !side.is_playing() && side.meta.loading.is_none() && side.meta.slot.is_some() {
            self.send(Command::Eject(Deck::from_index(idle).id()));
            self.decks[idle].reset();
        }
        self.vt.hour.air_at_cut = air;
        self.vt.hour.deadline = Some(Instant::now() + HOUR_WINDOW);
        self.vt.hour.jingle_wanted = Some(jingle.clone()).filter(|j| !j.is_empty());
        let cached = self
            .vt
            .hour
            .jingle
            .as_ref()
            .is_some_and(|(p, _)| *p == jingle);
        if !jingle.is_empty() && !cached {
            let path = jingle.clone();
            self.decode_async(PathBuf::from(&jingle), move |result| {
                Work::HourJingleDecoded { path, result }
            });
        }
        journal::info("heure pile : départ de la nouvelle grille");
        self.fill_automix();
        self.emit_playlist();
    }

    // [VTR-23]
    pub(super) fn on_hour_jingle_decoded(&mut self, path: String, result: Result<Track, String>) {
        match result {
            Ok(t) => self.vt.hour.jingle = Some((path, Arc::new(t))),
            Err(e) => self.notice(
                "warn",
                format!("Jingle de l'heure pile illisible ({path}) : {e}"),
            ),
        }
    }

    // [VTR-24]
    fn play_hour_jingle(&mut self) {
        let Some(wanted) = self.vt.hour.jingle_wanted.take() else {
            return;
        };
        if let Some((p, t)) = &self.vt.hour.jingle {
            if *p == wanted {
                let track = t.clone();
                self.send(Command::PlaySfx {
                    pad: HOUR_PAD,
                    track,
                    looped: false,
                });
            }
        }
    }

    // [VTR-25]
    pub(super) fn hour_budget(&self, pending: &[Entry]) -> Option<f64> {
        let now = Local::now();
        let next = now + chrono::Duration::hours(1);
        let wd = next.weekday().num_days_from_monday() as usize;
        scheduled(&self.rot.rotation, wd, next.hour() as usize)?.on_hour()?;
        let to_hour = 3600.0 - (now.minute() * 60 + now.second()) as f64;
        if to_hour > HOUR_FIT_WINDOW {
            return None;
        }
        let rate = self.sample_rate as f64;
        let idle = &self.decks[1 - self.on_air_side()];
        let idle_secs = if idle.is_cued() && !idle.is_playing() {
            idle.status.frames as f64 / rate
        } else {
            0.0
        };
        let queued: f64 = self
            .upnext
            .entries()
            .iter()
            .chain(pending)
            .filter_map(|e| e.duration)
            .sum();
        let ahead = self.air_remaining().unwrap_or(0.0) + idle_secs + queued;
        Some(to_hour - ahead + HOUR_WINDOW.as_secs_f64())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_folder_is_recognised_whatever_its_case() {
        assert!(is_voice(Path::new("/m/VOIX/voix-1.wav")));
        assert!(is_voice(Path::new("/m/Voix/a.wav")));
        assert!(!is_voice(Path::new("/m/VOIX2/a.wav")));
        assert!(!is_voice(Path::new("/m/a.wav")));
    }

    #[test]
    fn wav_writer_patches_sizes() {
        let path = std::env::temp_dir().join(format!("blast-wav-{}.wav", std::process::id()));
        let mut w = Wav::create(&path, 8000).unwrap();
        w.write(&[0.0, 0.5, -1.0, 2.0]).unwrap();
        assert_eq!(w.finish().unwrap(), 4);
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(bytes.len(), 44 + 8);
        assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap()), 44);
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 8);
        assert_eq!(i16::from_le_bytes([bytes[48], bytes[49]]), -i16::MAX);
        assert_eq!(i16::from_le_bytes([bytes[50], bytes[51]]), i16::MAX);
    }
}
