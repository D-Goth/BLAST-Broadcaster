mod antenna;
mod automation;
mod blindtest;
mod cast;
mod chat;
mod commands;
mod decks;
mod jingles;
mod library_db;
mod obs;
mod pads;
mod playlist_ops;
mod queue;
mod rotation;
mod views;
mod voice;
mod voicetrack;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use blast_core::engine::Engine;
use blast_core::{master_preset, Command, Event, Track};
use blast_library::History;
use crossbeam_channel::{unbounded, Receiver, RecvTimeoutError, Sender};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::config::{AppConfig, CategorySettings};
use crate::journal;
use crate::playlist::{Entry, Playlist};
use crate::secrets::Secrets;

#[cfg(test)]
pub use commands::ObsAction;
pub use commands::{Deck, UiCommand};

use automation::AutoState;
use cast::CastState;
use chat::ChatState;
use decks::DeckSide;
use jingles::JingleState;
use obs::ObsState;
use pads::PadState;
use queue::QueueState;
use rotation::RotationState;
use views::{Notice, EV_NOTICE};
use voice::MicState;
use voicetrack::VoiceTrackState;

// [CTL-189]
const DECK_GAIN_MIN_DB: f32 = -60.0;
const DECK_GAIN_MAX_DB: f32 = 6.0;
// [CTL-192]
const DECK_PITCH_MAX: f32 = 16.0;

// [CTL-01]
pub trait Ui: Send + 'static {
    fn emit(&self, event: &'static str, payload: serde_json::Value);
    fn pictures_dir(&self) -> PathBuf;
    fn voice_dir(&self) -> PathBuf {
        std::env::temp_dir().join("BLAST").join("VOIX")
    }
}

// [CTL-02]
struct TauriUi(AppHandle);

impl Ui for TauriUi {
    fn emit(&self, event: &'static str, payload: serde_json::Value) {
        if let Err(e) = self.0.emit(event, payload) {
            journal::warn(format!("émission {event} impossible : {e}"));
        }
    }

    fn pictures_dir(&self) -> PathBuf {
        self.0
            .path()
            .picture_dir()
            .unwrap_or_else(|_| std::env::temp_dir())
    }

    fn voice_dir(&self) -> PathBuf {
        self.0
            .path()
            .audio_dir()
            .or_else(|_| self.0.path().app_data_dir())
            .unwrap_or_else(|_| std::env::temp_dir())
            .join("BLAST")
            .join("VOIX")
    }
}

// [CTL-03]
pub struct Audio {
    engine: Option<Engine>,
    error: Option<String>,
    device: String,
    sample_rate: u32,
    virtual_mic: Result<Option<crate::virtual_mic::VirtualMic>, String>,
    aura_audio: Result<Option<blast_cast::aura_audio::AuraAudioServer>, String>,
}

// [CTL-193]
fn cue_device(config: &AppConfig) -> Option<String> {
    config
        .audio
        .cue_device
        .clone()
        .filter(|c| !c.is_empty() && Some(c) != config.audio.device.as_ref())
}

// [CTL-210]
pub const AIR_TRANSMITTER: &str = "émetteur";
pub const AIR_OBS: &str = "OBS / LENS";
pub const AIR_AURA: &str = "Aura (LENS)";

fn air_outputs(config: &AppConfig) -> Vec<(&'static str, String)> {
    let mut taken: Vec<String> = [config.audio.device.clone(), config.audio.cue_device.clone()]
        .into_iter()
        .flatten()
        .collect();
    let mut out = Vec::new();
    for (label, dev) in [
        (AIR_TRANSMITTER, config.antenna.transmitter_device.clone()),
        (AIR_OBS, config.audio.obs_device.clone()),
    ] {
        if let Some(d) = dev.filter(|d| !d.is_empty() && !taken.contains(d)) {
            taken.push(d.clone());
            let d = if d == crate::virtual_mic::VIRTUAL_DEVICE {
                blast_core::engine::PIPE_OUTPUT.to_string()
            } else {
                d
            };
            out.push((label, d));
        }
    }
    if config.aura_audio.enabled {
        out.push((AIR_AURA, blast_core::engine::PIPE_OUTPUT.to_string()));
    }
    out
}

// [CTL-04]
impl Audio {
    pub fn start(config: &AppConfig, aura_password: Option<String>) -> Self {
        let wanted = config.audio.device.clone();
        let mic = voice::mic_input(&config.voice);
        let cue = cue_device(config);
        let air_owned = air_outputs(config);
        let air: Vec<(&'static str, &str)> =
            air_owned.iter().map(|(l, d)| (*l, d.as_str())).collect();
        let (mut engine, error) =
            match Engine::start_with(wanted.as_deref(), mic.clone(), cue.as_deref(), &air) {
                Ok(e) => (Some(e), None),
                Err(first) => match wanted {
                    Some(_) => match Engine::start_with(None, mic, cue.as_deref(), &air) {
                        Ok(e) => (
                            Some(e),
                            Some(format!("{first} — sortie par défaut utilisée")),
                        ),
                        Err(e) => (None, Some(e.to_string())),
                    },
                    None => (None, Some(first.to_string())),
                },
            };
        if let Some(e) = &error {
            journal::error(format!("audio : {e}"));
        }
        for label in [AIR_TRANSMITTER, AIR_OBS] {
            if let Some(e) = engine.as_ref().and_then(|e| e.air_output(label).1) {
                journal::error(format!("sortie {label} : {e}"));
            }
        }
        let rate = engine.as_ref().map_or(48_000, |e| e.sample_rate());
        let virtual_mic = match engine.as_mut().and_then(|e| e.take_air_pipe(AIR_OBS)) {
            Some(ring) => crate::virtual_mic::VirtualMic::start(ring, rate).map(Some),
            None => Ok(None),
        };
        if let Err(e) = &virtual_mic {
            journal::error(format!("sortie {AIR_OBS} : {e}"));
        }
        // [CTL-212]
        let aura_audio = match engine.as_mut().and_then(|e| e.take_air_pipe(AIR_AURA)) {
            Some(ring) => blast_cast::aura_audio::AuraAudioServer::start(
                ring,
                blast_cast::aura_audio::AuraAudioConfig {
                    network: config.aura_audio.network,
                    port: config.aura_audio.port,
                    password: aura_password,
                    rate,
                },
            )
            .map(Some),
            None => Ok(None),
        };
        if let Err(e) = &aura_audio {
            journal::error(format!("son vers LENS (Aura) : {e}"));
        }
        Self {
            sample_rate: rate,
            device: engine
                .as_ref()
                .map(|e| e.device_name().to_string())
                .unwrap_or_default(),
            engine,
            error,
            virtual_mic,
            aura_audio,
        }
    }

    #[cfg(test)]
    pub fn none(sample_rate: u32) -> Self {
        Self {
            engine: None,
            error: Some("test".into()),
            device: String::new(),
            sample_rate,
            virtual_mic: Ok(None),
            aura_audio: Ok(None),
        }
    }
}

// [CTL-05]
enum Work {
    Scanned {
        entries: Vec<Entry>,
        index: Option<usize>,
        to_deck: Option<Deck>,
        upnext: bool,
    },
    Decoded {
        deck: Deck,
        job: u64,
        result: Result<Track, String>,
        play: bool,
    },
    PadDecoded {
        index: u16,
        path: PathBuf,
        result: Result<Track, String>,
    },
    Listeners {
        id: String,
        result: Result<blast_cast::Listeners, String>,
    },
    LibraryBatch(Vec<blast_library::TrackMeta>),
    Rds(blast_cast::rds::RdsStatus),
    LibraryDone {
        files: usize,
    },
    JinglesScanned {
        generation: u64,
        entries: Vec<Entry>,
    },
    JingleDecoded {
        generation: u64,
        index: usize,
        result: Result<Track, String>,
    },
    Chat(chat::ChatSource, u64, blast_live::ChatEvent),
    VoiceRecorded {
        path: PathBuf,
        keep: bool,
        result: Result<f64, String>,
    },
    VoiceDecoded {
        id: u64,
        result: Result<Track, String>,
    },
    HourJingleDecoded {
        path: String,
        result: Result<Track, String>,
    },
    BlindJingle {
        path: String,
        result: Result<Track, String>,
    },
    Eva {
        label: &'static str,
        round: Option<usize>,
        result: Result<String, String>,
    },
}

// [CTL-06]
pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

// [CTL-07]
pub fn now_secs() -> i64 {
    (now_ms() / 1000) as i64
}

// [CTL-08]
pub fn spawn(
    app: AppHandle,
    secrets: Arc<Secrets>,
    config: AppConfig,
    warning: Option<String>,
    db_path: PathBuf,
    lib_info: crate::database::SharedLibInfo,
) -> Result<Sender<UiCommand>, String> {
    let (tx, rx) = unbounded();
    thread::Builder::new()
        .name("blast-controller".into())
        .spawn(move || {
            let audio = Audio::start(&config, secrets.get(crate::secrets::AURA_KEY));
            let (library, warning) = open_library(
                &db_path,
                &config.database,
                &secrets,
                config.automation.memory_size,
                warning,
            );
            let mut c = Controller::new(
                Box::new(TauriUi(app)),
                rx,
                secrets,
                config,
                warning,
                audio,
                library,
            );
            c.db.path = db_path.clone();
            c.db.info = lib_info;
            c.refresh_lib_info();
            c.restore_queue(db_path.with_file_name("playlist.json"));
            c.restore_blind(db_path.with_file_name("blindtest.json"));
            if c.chat.settings.autoconnect {
                c.chat_connect();
            }
            c.run()
        })
        .map_err(|e| format!("contrôleur : {e}"))?;
    Ok(tx)
}

// [CTL-09]
fn open_library(
    db_path: &Path,
    database: &crate::config::DatabaseSettings,
    secrets: &Secrets,
    memory_size: u32,
    warning: Option<String>,
) -> (Option<History>, Option<String>) {
    let opened = crate::database::open_store(db_path, database, secrets, now_secs())
        .and_then(|store| History::new(store, memory_size as usize));
    match opened {
        Ok(h) => (Some(h), warning),
        Err(e) => {
            journal::error(format!("base {} : {e}", db_path.display()));
            (
                None,
                Some(format!(
                    "Base de données indisponible ({e}) : historique et règles de séparation désactivés. {}",
                    warning.unwrap_or_default()
                )),
            )
        }
    }
}

// [CTL-10]
struct Controller {
    ui: Box<dyn Ui>,
    rx: Receiver<UiCommand>,
    work_tx: Sender<Work>,
    work_rx: Receiver<Work>,
    secrets: Arc<Secrets>,
    engine: Option<Engine>,
    virtual_mic: Result<Option<crate::virtual_mic::VirtualMic>, String>,
    aura_audio: Result<Option<blast_cast::aura_audio::AuraAudioServer>, String>,
    audio_error: Option<String>,
    device: String,
    sample_rate: u32,
    playlist: Playlist,
    upnext: Playlist,
    decks: [DeckSide; 2],
    crossfader: f32,
    peak: [f32; 2],
    deck_peak: [[f32; 2]; 2],
    deck_gain_db: [f32; 2],
    deck_pitch: [f32; 2],
    deck_cue: [bool; 2],
    normalize: Option<f32>,
    reduction: f32,
    automix: bool,
    fade: f32,
    next_job: u64,
    pending_fade: Option<Deck>,
    master_preset: String,
    startup_warning: Option<String>,
    cast: CastState,
    pads: PadState,
    mic: MicState,
    obs: ObsState,
    auto: AutoState,
    jingles: JingleState,
    categories: CategorySettings,
    rot: RotationState,
    queue: QueueState,
    chat: ChatState,
    antenna: antenna::AntennaState,
    vt: VoiceTrackState,
    db: library_db::DbState,
    blind: blindtest::BlindState,
}

impl Controller {
    // [CTL-11]
    fn new(
        ui: Box<dyn Ui>,
        rx: Receiver<UiCommand>,
        secrets: Arc<Secrets>,
        config: AppConfig,
        startup_warning: Option<String>,
        audio: Audio,
        library: Option<History>,
    ) -> Self {
        let (work_tx, work_rx) = unbounded();
        let mic = MicState::from_engine(audio.engine.as_ref());
        let voice_dir = ui.voice_dir();
        let mut c = Self {
            ui,
            rx,
            work_tx,
            work_rx,
            secrets,
            cast: CastState::new(config.outputs.clone(), audio.sample_rate),
            engine: audio.engine,
            virtual_mic: audio.virtual_mic,
            aura_audio: audio.aura_audio,
            audio_error: audio.error,
            device: audio.device,
            sample_rate: audio.sample_rate,
            playlist: Playlist::default(),
            upnext: Playlist::starting_at(crate::playlist::UPNEXT_FIRST_ID),
            decks: Default::default(),
            crossfader: 0.0,
            peak: [0.0; 2],
            deck_peak: [[0.0; 2]; 2],
            deck_gain_db: [f32::NAN; 2],
            deck_pitch: [0.0; 2],
            deck_cue: [false; 2],
            normalize: config.audio.normalize_target(),
            reduction: 0.0,
            automix: false,
            fade: 6.0,
            next_job: 0,
            pending_fade: None,
            master_preset: config.audio.master_preset.clone(),
            startup_warning,
            pads: PadState::default(),
            mic,
            obs: ObsState::new(config.aura.clone()),
            auto: AutoState::new(library, config.automation.clone()),
            jingles: JingleState::default(),
            categories: config.categories.clone(),
            rot: RotationState::new(config.rotation.clone(), &config.library),
            queue: QueueState::default(),
            chat: ChatState::new(config.chat.clone()),
            antenna: antenna::AntennaState::new(config.antenna.clone()),
            vt: VoiceTrackState::new(config.voicetrack.clone(), voice_dir),
            db: library_db::DbState::new(config.database.clone()),
            blind: blindtest::BlindState::new(config.blind_test.clone(), config.eva.clone()),
        };
        c.load_kind_overrides();
        c.send(Command::SetMasterParams(master_preset(&c.master_preset)));
        if c.obs.settings.auto_connect {
            c.obs_connect();
        }
        c.send_automix();
        c.apply_voice(&config.voice);
        c.apply_deck_gains(config.audio.deck_gain_db);
        c.sync_pads(&config.soundboard);
        c.sync_jingles(&config.jingles);
        c.load_library_tracks();
        c.rot.refresh_lists();
        c.library_rescan();
        c.apply_antenna(config.antenna.clone());
        c
    }

    // [CTL-12]
    fn run(mut self) {
        loop {
            match self.rx.recv_timeout(Duration::from_millis(15)) {
                Ok(cmd) => {
                    self.handle(cmd);
                    while let Ok(cmd) = self.rx.try_recv() {
                        self.handle(cmd);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            self.drain_work();
            self.pump_engine();
            self.pump_master();
            self.pump_obs();
            self.pump_caster();
            self.poll_listeners();
            self.housekeeping();
            self.save_queue_if_due();
        }
        self.flush_queue();
        self.cast.caster.stop_all();
    }

    // [CTL-13]
    fn drain_work(&mut self) {
        while let Ok(w) = self.work_rx.try_recv() {
            self.on_work(w);
        }
    }

    // [CTL-14]
    fn pump_engine(&mut self) {
        let mut events = Vec::new();
        if let Some(engine) = &self.engine {
            let mut tick = None;
            for _ in 0..64 {
                match engine.try_event() {
                    Some(e @ Event::Tick { .. }) => tick = Some(e),
                    Some(e) => events.push(e),
                    None => break,
                }
            }
            events.extend(tick);
            engine.collect_garbage();
        }
        for e in events {
            self.on_event(e);
        }
    }

    // [CTL-15]
    fn send(&self, cmd: Command) {
        if let Some(e) = &self.engine {
            e.send(cmd);
        }
    }

    // [CTL-16]
    fn emit<T: Serialize>(&self, event: &'static str, payload: &T) {
        match serde_json::to_value(payload) {
            Ok(v) => self.ui.emit(event, v),
            Err(e) => journal::error(format!("sérialisation {event} : {e}")),
        }
    }

    // [CTL-17]
    fn notice(&self, level: &'static str, message: impl Into<String>) {
        let message = message.into();
        if level != "info" {
            journal::log(level, &message);
        }
        self.emit(EV_NOTICE, &Notice { level, message });
    }

    // [CTL-18]
    fn handle(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::Refresh => self.refresh(),
            UiCommand::Busy { reply } => {
                let _ = reply.send(self.busy_reason());
            }
            UiCommand::Cover { deck, reply } => {
                let cover = self.decks[deck.index()].meta.cover.as_ref();
                let _ = reply.send(cover.map(|(_, c)| c.clone()));
            }
            UiCommand::Wave { deck, reply } => {
                let track = self.decks[deck.index()].meta.track.as_ref();
                let _ = reply.send(track.map(|(_, t)| t.clone()));
            }
            UiCommand::Shutdown { done } => {
                self.flush_queue();
                self.virtual_mic = Ok(None);
                let _ = done.send(());
            }
            UiCommand::CastStart => self.start_casting(),
            UiCommand::VoiceRecord => self.voice_record_start(),
            UiCommand::SetKind { path, kind } => self.set_track_kind(path, kind),
            UiCommand::LibraryReload => self.library_reload(),
            UiCommand::Blind(cmd) => self.blind_command(cmd),
            UiCommand::HistoryRows {
                from,
                to,
                kind,
                reply,
            } => {
                let rows = self.history_rows(from, to, kind);
                let _ = reply.send(rows);
            }
            UiCommand::RotationTracks { reply } => {
                let _ = reply.send(self.rot.tracks.clone());
            }
            UiCommand::VoiceStop { keep } => self.voice_record_stop(keep),
            UiCommand::CastStop => self.stop_casting(),
            UiCommand::Next { deck } => self.next(deck),
            UiCommand::MicOpen { open } => self.mic_open(open),
            UiCommand::PadPlay { index } => self.pad_play(index),
            UiCommand::PadRelease { index } => self.pad_release(index),
            UiCommand::PadStopAll => self.send(Command::StopAllSfx),
            UiCommand::JinglePlay { index } => self.jingle_play(index),
            UiCommand::JingleStopAll => self.jingle_stop_all(),
            UiCommand::JingleRescan => self.rescan_jingles(),
            UiCommand::ChatConnect => self.chat_connect(),
            UiCommand::ChatDisconnect => self.chat_disconnect(),
            UiCommand::ChatSay { text } => self.chat_broadcast(&text),
            UiCommand::RequestAccept { id } => self.request_accept(id),
            UiCommand::RequestReject { id } => self.request_reject(id),
            UiCommand::LibraryRescan => self.library_rescan(),
            UiCommand::Obs(action) => self.handle_obs(action),
            UiCommand::HistoryClear => self.history_clear(),
            UiCommand::Config(cfg) => self.apply_config(*cfg),
            UiCommand::AddPaths {
                paths,
                index,
                queue,
            } => self.scan(paths, index, None, queue),
            UiCommand::LoadPaths { deck, paths } => self.scan(paths, None, Some(deck), false),
            UiCommand::Remove { id } => {
                if self.upnext.remove(id).is_none() {
                    self.playlist.remove(id);
                }
                self.emit_playlist();
            }
            UiCommand::Move { id, to } => {
                if self.upnext.contains(id) {
                    self.upnext.move_to(id, to);
                } else {
                    self.playlist.move_to(id, to);
                }
                self.emit_playlist();
            }
            UiCommand::Transfer {
                id,
                to_queue,
                index,
            } => self.transfer(id, to_queue, index),
            UiCommand::QueueClear => {
                self.upnext.clear();
                self.emit_playlist();
            }
            UiCommand::Shuffle { spread } => self.shuffle(spread),
            UiCommand::Dedupe => self.dedupe(),
            UiCommand::SavePlaylist { path } => self.save_m3u(path),
            UiCommand::Clear => {
                self.playlist.clear();
                self.emit_playlist();
            }
            UiCommand::LoadEntry { id, deck } => self.load_entry(id, deck),
            UiCommand::Play { deck } => self.play(deck),
            UiCommand::Pause { deck } => self.send(Command::Pause(deck.id())),
            UiCommand::Stop { deck } => self.stop(deck),
            UiCommand::Eject { deck } => self.eject(deck),
            UiCommand::Seek { deck, fraction } => self.seek(deck, fraction),
            UiCommand::Crossfader { value } => {
                self.crossfader = value.clamp(0.0, 1.0);
                self.send(Command::SetCrossfader(self.crossfader));
            }
            UiCommand::Crossfade { to } => self.fade_or_fetch(to),
            UiCommand::AutoMix { enabled } => {
                self.automix = enabled;
                self.send_automix();
                self.fill_automix();
            }
            UiCommand::DeckGain { deck, db } => {
                let mut gains = self.deck_gain_db;
                gains[deck.index()] = db;
                self.apply_deck_gains(gains);
            }
            UiCommand::DeckPitch { deck, percent } => self.set_pitch(deck, percent),
            UiCommand::DeckCue { deck, on } => {
                self.deck_cue[deck.index()] = on;
                self.send(Command::SetCue(deck.id(), on));
            }
            UiCommand::FadeSeconds { value } => {
                self.fade = value.clamp(0.0, 30.0);
                self.send_automix();
            }
        }
        self.emit_state();
    }

    // [CTL-188]
    fn apply_deck_gains(&mut self, gains: [f32; 2]) {
        for (i, (db, deck)) in gains.into_iter().zip([Deck::A, Deck::B]).enumerate() {
            let db = db.clamp(DECK_GAIN_MIN_DB, DECK_GAIN_MAX_DB);
            if self.deck_gain_db[i] == db {
                continue;
            }
            self.deck_gain_db[i] = db;
            let gain = if db <= DECK_GAIN_MIN_DB {
                0.0
            } else {
                blast_core::dsp::db_to_gain(db)
            };
            self.send(Command::SetDeckGain(deck.id(), gain));
        }
    }

    // [CTL-195]
    pub(super) fn busy_reason(&self) -> Option<String> {
        if self.cast.caster.is_active() {
            Some("la diffusion est en cours".into())
        } else if self.mic.open {
            Some("le micro est ouvert".into())
        } else if self.decks.iter().any(|d| d.is_playing()) {
            Some("une platine est en lecture".into())
        } else {
            None
        }
    }

    // [CTL-191]
    fn set_pitch(&mut self, deck: Deck, percent: f32) {
        let p = if percent.is_finite() {
            (percent.clamp(-DECK_PITCH_MAX, DECK_PITCH_MAX) * 10.0).round() / 10.0
        } else {
            0.0
        };
        let i = deck.index();
        if self.deck_pitch[i] == p {
            return;
        }
        let old = self.deck_rate(i);
        self.deck_pitch[i] = p;
        let new = self.deck_rate(i);
        let st = &mut self.decks[i].status;
        st.frames = (st.frames as f64 * old / new) as usize;
        st.position = (st.position as f64 * old / new) as usize;
        self.send(Command::SetDeckRate(deck.id(), new));
    }

    pub(super) fn deck_rate(&self, i: usize) -> f64 {
        1.0 + self.deck_pitch[i] as f64 / 100.0
    }

    // [CTL-19]
    fn refresh(&mut self) {
        self.emit_playlist();
        self.emit_cast();
        self.emit_pads();
        self.emit_jingles();
        self.emit_library();
        self.emit_obs();
        self.emit_history();
        self.emit_chat_state();
        self.emit_chat_history();
        self.emit_antenna();
        self.emit_blind();
        if let Some(w) = self.startup_warning.take() {
            self.notice("warn", w);
        }
    }

    // [CTL-20]
    fn apply_config(&mut self, cfg: AppConfig) {
        if cfg.audio.master_preset != self.master_preset {
            self.master_preset = cfg.audio.master_preset.clone();
            self.send(Command::SetMasterParams(master_preset(&self.master_preset)));
        }
        self.apply_automation(cfg.automation.clone());
        self.apply_aura(cfg.aura.clone());
        self.apply_voice(&cfg.voice);
        self.apply_deck_gains(cfg.audio.deck_gain_db);
        self.normalize = cfg.audio.normalize_target();
        self.sync_pads(&cfg.soundboard);
        self.sync_jingles(&cfg.jingles);
        let mut cats = cfg.categories;
        cats.overrides = self.categories.overrides.clone();
        if cats != self.categories {
            self.categories = cats;
            if self.playlist.reclassify(&self.categories) {
                self.emit_playlist();
            }
        }
        self.apply_rotation(cfg.rotation, &cfg.library);
        self.apply_outputs(cfg.outputs);
        self.apply_chat(cfg.chat);
        self.apply_antenna(cfg.antenna);
        self.apply_voicetrack(cfg.voicetrack);
        self.apply_database(cfg.database);
        if cfg.eva != self.blind.eva {
            self.apply_eva(cfg.eva.clone());
        }
        if cfg.blind_test != self.blind.settings {
            self.apply_blind_settings(cfg.blind_test);
        }
    }

    // [CTL-21]
    fn on_work(&mut self, w: Work) {
        match w {
            Work::Scanned {
                entries,
                index,
                to_deck,
                upnext,
            } => {
                self.on_scanned(entries, index, to_deck, upnext);
                self.rescue_if_pending();
            }
            Work::Rds(s) => self.on_rds_status(s),
            Work::Listeners { id, result } => self.on_listeners(id, result),
            Work::PadDecoded {
                index,
                path,
                result,
            } => self.on_pad_decoded(index, path, result),
            Work::Decoded {
                deck,
                job,
                result,
                play,
            } => self.on_decoded(deck, job, result, play),
            Work::JinglesScanned {
                generation,
                entries,
            } => self.on_jingles_scanned(generation, entries),
            Work::LibraryBatch(batch) => self.on_library_batch(batch),
            Work::LibraryDone { files } => self.on_library_done(files),
            Work::JingleDecoded {
                generation,
                index,
                result,
            } => self.on_jingle_decoded(generation, index, result),
            Work::Chat(source, generation, e) => self.on_chat(source, generation, e),
            Work::VoiceRecorded { path, keep, result } => {
                self.on_voice_recorded(path, keep, result)
            }
            Work::VoiceDecoded { id, result } => self.on_voice_decoded(id, result),
            Work::HourJingleDecoded { path, result } => self.on_hour_jingle_decoded(path, result),
            Work::BlindJingle { path, result } => self.on_blind_jingle(path, result),
            Work::Eva {
                label,
                round,
                result,
            } => self.on_eva_result(label, round, result),
        }
    }

    // [CTL-22]
    fn on_event(&mut self, e: Event) {
        match e {
            Event::Tick {
                decks,
                crossfader,
                peak,
                deck_peak,
                sfx,
                mic_peak,
                mic_open,
                duck,
                reduction,
            } => {
                self.reduction = reduction;
                self.pads.mask = sfx;
                self.mic.peak = mic_peak;
                self.mic.open = mic_open;
                self.mic.duck = duck;
                for (side, d) in self.decks.iter_mut().zip(decks.iter()) {
                    if side.meta.loading.is_none() {
                        side.status = *d;
                    }
                }
                self.crossfader = crossfader;
                self.peak = peak;
                self.deck_peak = deck_peak;
                self.voice_tick();
                self.blind_tick();
                self.hour_tick();
                self.fill_automix();
                self.update_song();
                self.update_rds();
                self.check_silence();
                self.track_history();
                self.emit_state();
            }
            Event::Ended(id) => {
                self.on_ended(id.index());
                self.track_history();
                self.fill_automix();
                self.emit_state();
            }
            Event::AutoTransition { .. } | Event::CrossfadeDone { .. } => self.emit_state(),
            Event::SfxEnded(i) => {
                self.on_voice_ended(i);
                self.emit_state();
            }
        }
    }

    // [CTL-23]
    fn on_air_side(&self) -> usize {
        if self.crossfader < 0.5 {
            0
        } else {
            1
        }
    }
}
