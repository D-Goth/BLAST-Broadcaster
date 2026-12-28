use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use blast_core::{decode_file, is_audio_path, Command, Track, VOICE_BASE};
use blast_library::Kind;
use crossbeam_channel::{unbounded, Sender};
use serde::{Deserialize, Serialize};

use super::commands::Deck;
use super::views::EV_BLIND;
use super::{Controller, Work};
use crate::config::{BlindTestSettings, EvaSettings};
use crate::eva::{self, Candidate, Deviner, EvaMessage};
use crate::journal;
use crate::playlist::make_entry;
use crate::secrets::EVA_KEY;

// [BLT-01]
const JINGLE_PAD: u16 = VOICE_BASE + 10;
// [BLT-02]
const FADE_SECS: f64 = 1.5;
// [BLT-03]
const MAX_ITEMS: usize = 200;

// [BLT-04]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlindItem {
    pub id: u64,
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub duration: Option<f64>,
    pub start: Option<f64>,
    #[serde(default)]
    pub guess: Deviner,
}

impl BlindItem {
    pub fn answer(&self) -> String {
        match (self.artist.trim(), self.title.trim()) {
            ("", t) => t.to_string(),
            (a, t) => format!("{a} - {t}"),
        }
    }
}

// [BLT-05]
#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    Loading,
    Extract { ends: Instant },
    Waiting { reveal_at: Instant },
    Revealed { next_at: Option<Instant> },
}

// [BLT-06]
struct Run {
    idx: usize,
    phase: Phase,
    deck: Deck,
    job: Option<u64>,
    automix_was: bool,
}

// [BLT-07]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case", tag = "do")]
pub enum BlindCommand {
    Add { paths: Vec<PathBuf> },
    Remove { id: u64 },
    Move { id: u64, to: usize },
    SetStart { id: u64, start: Option<f64> },
    SetGuess { id: u64, guess: Deviner },
    Clear,
    Start,
    Reveal,
    Next,
    Stop,
}

// [BLT-08]
#[derive(Debug, Clone, Serialize)]
pub struct BlindView<'a> {
    pub items: &'a [BlindItem],
    pub running: bool,
    pub idx: Option<usize>,
    pub phase: &'static str,
    pub extract_s: u32,
    pub elapsed: f64,
    pub reveal_in: Option<f64>,
    pub next_in: Option<f64>,
    pub warnings: &'a [Option<String>],
    pub eva_on: bool,
    pub eva: Option<&'a EvaStatus>,
}

// [BLT-23]
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct EvaStatus {
    pub ok: bool,
    pub text: String,
}

// [BLT-24]
pub(super) struct EvaJob {
    pub url: String,
    pub msg: EvaMessage,
    pub round: Option<usize>,
}

// [BLT-09]
pub struct BlindState {
    pub settings: BlindTestSettings,
    pub items: Vec<BlindItem>,
    next_id: u64,
    run: Option<Run>,
    jingle: Option<(String, Arc<Track>)>,
    file: Option<PathBuf>,
    started: Option<Instant>,
    last_emit: Option<Instant>,
    pub eva: EvaSettings,
    pub(super) eva_tx: Option<Sender<EvaJob>>,
    eva_status: Option<EvaStatus>,
    warnings: Vec<Option<String>>,
}

impl BlindState {
    pub fn new(settings: BlindTestSettings, eva: EvaSettings) -> Self {
        Self {
            eva,
            eva_tx: None,
            eva_status: None,
            warnings: Vec::new(),
            settings,
            items: Vec::new(),
            next_id: 1,
            run: None,
            jingle: None,
            file: None,
            started: None,
            last_emit: None,
        }
    }

    pub fn active(&self) -> bool {
        self.run.is_some()
    }

    // [BLT-10]
    pub fn output_text(&self) -> Option<String> {
        let run = self.run.as_ref()?;
        Some(match run.phase {
            Phase::Revealed { .. } => self.items.get(run.idx).map(BlindItem::answer)?,
            _ => match self.items.get(run.idx).map(|i| i.guess) {
                Some(Deviner::Titre) => self.settings.mask_title.clone(),
                _ => self.settings.mask.clone(),
            },
        })
    }

    pub fn hides_history(&self) -> bool {
        self.run.is_some()
    }

    fn save(&self) {
        let Some(path) = &self.file else {
            return;
        };
        if let Ok(text) = serde_json::to_string_pretty(&self.items) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, path);
            }
        }
    }
}

// [BLT-11]
pub fn start_frame(item: &BlindItem, extract: f64, rate: u32, seed: u64) -> usize {
    let total = item.duration.unwrap_or(0.0);
    let secs = match item.start {
        Some(s) => s.max(0.0),
        None if total > extract * 2.0 => {
            let lo = total * 0.15;
            let hi = (total * 0.65).min(total - extract - 5.0).max(lo);
            lo + (hi - lo) * ((seed % 1000) as f64 / 1000.0)
        }
        None => 0.0,
    };
    let secs = if total > 0.0 {
        secs.min((total - extract).max(0.0))
    } else {
        secs
    };
    (secs * rate as f64) as usize
}

fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos() as u64 ^ d.as_secs())
}

impl Controller {
    // [BLT-12]
    pub(super) fn restore_blind(&mut self, path: PathBuf) {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(items) = serde_json::from_str::<Vec<BlindItem>>(&text) {
                self.blind.next_id = items.iter().map(|i| i.id).max().unwrap_or(0) + 1;
                self.blind.items = items.into_iter().take(MAX_ITEMS).collect();
            }
        }
        self.blind.file = Some(path);
        self.blind_refresh_warnings();
    }

    pub(super) fn apply_blind_settings(&mut self, settings: BlindTestSettings) {
        self.blind.settings = settings;
        self.emit_blind();
    }

    // [BLT-13]
    pub(super) fn emit_blind(&self) {
        let b = &self.blind;
        let now = Instant::now();
        let left = |t: Instant| t.saturating_duration_since(now).as_secs_f64();
        let (phase, reveal_in, next_in) = match b.run.as_ref().map(|r| r.phase) {
            None => ("arret", None, None),
            Some(Phase::Loading) => ("chargement", None, None),
            Some(Phase::Extract { .. }) => ("extrait", None, None),
            Some(Phase::Waiting { reveal_at }) => ("attente", Some(left(reveal_at)), None),
            Some(Phase::Revealed { next_at }) => ("reponse", None, next_at.map(left)),
        };
        let elapsed = match (b.run.as_ref().map(|r| r.phase), b.started) {
            (Some(Phase::Extract { .. }), Some(s)) => s.elapsed().as_secs_f64(),
            _ => 0.0,
        };
        self.emit(
            EV_BLIND,
            &BlindView {
                items: &b.items,
                running: b.run.is_some(),
                idx: b.run.as_ref().map(|r| r.idx),
                phase,
                extract_s: b.settings.extract_s,
                elapsed,
                reveal_in,
                next_in,
                warnings: &b.warnings,
                eva_on: b.eva.enabled,
                eva: b.eva_status.as_ref(),
            },
        );
    }

    // [BLT-14]
    pub(super) fn blind_command(&mut self, cmd: BlindCommand) {
        match cmd {
            BlindCommand::Add { paths } => {
                let mut files = Vec::new();
                for p in paths {
                    collect_audio(&p, &mut files, 0);
                }
                for p in files {
                    if self.blind.items.len() >= MAX_ITEMS {
                        self.notice("warn", format!("Blind test limité à {MAX_ITEMS} extraits."));
                        break;
                    }
                    let e = make_entry(&p, &self.categories);
                    self.blind.items.push(BlindItem {
                        id: self.blind.next_id,
                        path: p,
                        title: e.title,
                        artist: e.artist,
                        duration: e.duration,
                        start: None,
                        guess: Deviner::Artiste,
                    });
                    self.blind.next_id += 1;
                }
                self.blind.save();
            }
            BlindCommand::Remove { id } => {
                if self.blind_current_id() == Some(id) {
                    return;
                }
                self.blind.items.retain(|i| i.id != id);
                self.blind_fix_index();
                self.blind.save();
            }
            BlindCommand::Move { id, to } => {
                if self.blind.active() {
                    return;
                }
                if let Some(from) = self.blind.items.iter().position(|i| i.id == id) {
                    let item = self.blind.items.remove(from);
                    let to = to.min(self.blind.items.len());
                    self.blind.items.insert(to, item);
                    self.blind.save();
                }
            }
            BlindCommand::SetStart { id, start } => {
                if let Some(i) = self.blind.items.iter_mut().find(|i| i.id == id) {
                    i.start = start.filter(|s| s.is_finite() && *s >= 0.0);
                    self.blind.save();
                }
            }
            BlindCommand::SetGuess { id, guess } => {
                if self.blind_current_id() == Some(id) {
                    return;
                }
                if let Some(i) = self.blind.items.iter_mut().find(|i| i.id == id) {
                    i.guess = guess;
                    self.blind.save();
                }
            }
            BlindCommand::Clear => {
                if !self.blind.active() {
                    self.blind.items.clear();
                    self.blind.save();
                }
            }
            BlindCommand::Start => self.blind_start(),
            BlindCommand::Reveal => self.blind_reveal(),
            BlindCommand::Next => self.blind_next(),
            BlindCommand::Stop => self.blind_stop(),
        }
        self.blind_refresh_warnings();
        self.emit_blind();
    }

    fn blind_current_id(&self) -> Option<u64> {
        let r = self.blind.run.as_ref()?;
        self.blind.items.get(r.idx).map(|i| i.id)
    }

    fn blind_fix_index(&mut self) {
        if let Some(r) = self.blind.run.as_mut() {
            r.idx = r.idx.min(self.blind.items.len().saturating_sub(1));
        }
    }

    // [BLT-15]
    fn blind_start(&mut self) {
        if self.blind.active() {
            return;
        }
        self.blind_refresh_warnings();
        let flagged: Vec<u64> = self
            .blind
            .items
            .iter()
            .zip(&self.blind.warnings)
            .filter(|(_, w)| w.is_some())
            .map(|(i, _)| i.id)
            .collect();
        if !flagged.is_empty() {
            self.blind.items.retain(|i| !flagged.contains(&i.id));
            self.blind.save();
            self.blind_refresh_warnings();
            let n = flagged.len();
            self.notice(
                "warn",
                format!(
                    "{n} morceau{} signalé{} retiré{} de la liste du blind test.",
                    if n > 1 { "x" } else { "" },
                    if n > 1 { "s" } else { "" },
                    if n > 1 { "s" } else { "" }
                ),
            );
        }
        if self.blind.items.is_empty() {
            self.notice("warn", "La liste du blind test est vide.");
            return;
        }
        self.blind.eva_status = None;
        self.eva_send(EvaMessage::Debut, None);
        let automix_was = self.automix;
        if self.automix {
            self.automix = false;
            self.send_automix();
        }
        let deck = Deck::from_index(1 - self.on_air_side());
        self.blind.run = Some(Run {
            idx: 0,
            phase: Phase::Loading,
            deck,
            job: None,
            automix_was,
        });
        self.blind_prepare_jingle();
        journal::info("blind test lancé");
        self.blind_load();
    }

    // [BLT-16]
    fn blind_prepare_jingle(&mut self) {
        let path = self.blind.settings.wait_jingle.trim().to_string();
        let cached = self.blind.jingle.as_ref().is_some_and(|(p, _)| *p == path);
        if path.is_empty() || cached {
            return;
        }
        let tx = self.work_tx.clone();
        let rate = self.sample_rate;
        std::thread::spawn(move || {
            let result = decode_file(Path::new(&path), rate).map_err(|e| e.to_string());
            let _ = tx.send(Work::BlindJingle { path, result });
        });
    }

    pub(super) fn on_blind_jingle(&mut self, path: String, result: Result<Track, String>) {
        match result {
            Ok(t) => self.blind.jingle = Some((path, Arc::new(t))),
            Err(e) => self.notice("warn", format!("Jingle d'attente illisible : {e}")),
        }
    }

    // [BLT-17]
    fn blind_load(&mut self) {
        let Some(run) = self.blind.run.as_ref() else {
            return;
        };
        let Some(item) = self.blind.items.get(run.idx).cloned() else {
            self.blind_stop();
            return;
        };
        let deck = run.deck;
        let mut entry = make_entry(&item.path, &self.categories);
        entry.title = item.title.clone();
        entry.artist = item.artist.clone();
        self.request_load(deck, entry, false);
        let job = self.decks[deck.index()].meta.loading;
        if let Some(r) = self.blind.run.as_mut() {
            r.job = job;
            r.phase = Phase::Loading;
        }
        self.update_song();
    }

    // [BLT-18]
    pub(super) fn blind_on_decoded(&mut self, deck: Deck, job: u64) -> bool {
        let Some(run) = self.blind.run.as_ref() else {
            return false;
        };
        if run.deck != deck || run.job != Some(job) {
            return false;
        }
        let Some(item) = self.blind.items.get(run.idx) else {
            return false;
        };
        let extract = self.blind.settings.extract_s as f64;
        let frame = start_frame(item, extract, self.sample_rate, seed());
        self.send(Command::Seek(deck.id(), frame));
        if self.is_playing(1 - deck.index()) {
            self.crossfade_to(deck);
        } else {
            self.crossfader = deck.id().crossfader_side();
            self.send(Command::SetCrossfader(self.crossfader));
            self.send(Command::Play(deck.id()));
        }
        self.blind.started = Some(Instant::now());
        if let Some(r) = self.blind.run.as_mut() {
            r.job = None;
            r.phase = Phase::Extract {
                ends: Instant::now() + Duration::from_secs_f64(extract),
            };
        }
        self.blind_send_round();
        self.emit_blind();
        true
    }

    fn blind_fade_out(&mut self, deck: Deck) {
        if self.is_playing(deck.index()) {
            let frames = (FADE_SECS * self.sample_rate as f64) as usize;
            self.send(Command::StartCrossfade {
                to: Deck::from_index(1 - deck.index()).id(),
                frames,
            });
        }
    }

    // [BLT-19]
    pub(super) fn blind_tick(&mut self) {
        let Some(run) = self.blind.run.as_ref() else {
            return;
        };
        let now = Instant::now();
        let deck = run.deck;
        if self
            .blind
            .last_emit
            .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(500))
        {
            self.blind.last_emit = Some(now);
            self.emit_blind();
        }
        let Some(run) = self.blind.run.as_ref() else {
            return;
        };
        match run.phase {
            Phase::Loading => {}
            Phase::Extract { ends } if now >= ends => {
                self.blind_fade_out(deck);
                let delay = self.blind.settings.reveal_delay_s;
                if delay == 0 {
                    self.blind_set_revealed();
                } else {
                    if let Some((_, t)) = &self.blind.jingle {
                        self.send(Command::PlaySfx {
                            pad: JINGLE_PAD,
                            track: t.clone(),
                            looped: true,
                        });
                    }
                    if let Some(r) = self.blind.run.as_mut() {
                        r.phase = Phase::Waiting {
                            reveal_at: now + Duration::from_secs(delay as u64),
                        };
                    }
                }
                self.emit_blind();
            }
            Phase::Waiting { reveal_at } if now >= reveal_at => {
                self.blind_set_revealed();
                self.emit_blind();
            }
            Phase::Revealed { next_at: Some(t) } if now >= t => self.blind_next(),
            _ => {}
        }
    }

    fn blind_set_revealed(&mut self) {
        self.send(Command::StopSfx(JINGLE_PAD));
        let next = self.blind.settings.next_after_s;
        if let Some(r) = self.blind.run.as_mut() {
            r.phase = Phase::Revealed {
                next_at: next.map(|s| Instant::now() + Duration::from_secs(s as u64)),
            };
        }
        self.update_song();
    }

    // [BLT-20]
    fn blind_reveal(&mut self) {
        let Some(run) = self.blind.run.as_ref() else {
            return;
        };
        match run.phase {
            Phase::Extract { .. } => {
                let deck = run.deck;
                self.eva_send(EvaMessage::Reveler, None);
                self.blind_fade_out(deck);
                self.blind_set_revealed();
            }
            Phase::Waiting { .. } => {
                self.eva_send(EvaMessage::Reveler, None);
                self.blind_set_revealed();
            }
            Phase::Loading => self.blind_set_revealed(),
            Phase::Revealed { .. } => {}
        }
    }

    // [BLT-21]
    fn blind_next(&mut self) {
        let Some(run) = self.blind.run.as_ref() else {
            return;
        };
        let (idx, deck) = (run.idx + 1, run.deck);
        if idx >= self.blind.items.len() {
            self.blind_stop();
            return;
        }
        self.send(Command::StopSfx(JINGLE_PAD));
        if self.is_playing(deck.index()) {
            self.blind_fade_out(deck);
        }
        let next_deck = Deck::from_index(1 - deck.index());
        if let Some(r) = self.blind.run.as_mut() {
            r.idx = idx;
            r.deck = next_deck;
        }
        self.blind_load();
        self.emit_blind();
    }

    // [BLT-22]
    fn blind_stop(&mut self) {
        let Some(run) = self.blind.run.take() else {
            return;
        };
        self.send(Command::StopSfx(JINGLE_PAD));
        self.blind_fade_out(run.deck);
        for d in &mut self.decks {
            d.meta.path = None;
        }
        self.blind.started = None;
        self.cast.song.clear();
        if run.automix_was {
            self.automix = true;
            self.send_automix();
            self.fill_automix();
        }
        self.update_song();
        self.eva_send(EvaMessage::Fin, None);
        journal::info("blind test arrêté");
        self.emit_blind();
    }
}

impl Controller {
    pub(super) fn apply_eva(&mut self, eva: EvaSettings) {
        self.blind.eva = eva;
        self.blind_refresh_warnings();
        self.emit_blind();
    }

    // [BLT-25]
    fn blind_candidate(&self, item: &BlindItem) -> Candidate {
        let key = item.path.to_string_lossy();
        let (genre, year) = self
            .rot
            .index
            .get(key.as_ref())
            .and_then(|&i| self.rot.tracks.get(i))
            .map_or((String::new(), None), |t| (t.genre.clone(), t.year));
        Candidate::new(&item.artist, &item.title, &genre, year)
    }

    fn blind_pool(&self) -> Vec<Candidate> {
        self.rot
            .tracks
            .iter()
            .filter(|t| t.kind == Kind::Morceau)
            .map(|t| Candidate::new(&t.artist, &t.title, &t.genre, t.year))
            .collect()
    }

    // [BLT-26]
    pub(super) fn blind_refresh_warnings(&mut self) {
        let eva_on = self.blind.eva.enabled;
        let pool = if eva_on {
            self.blind_pool()
        } else {
            Vec::new()
        };
        let warnings = self
            .blind
            .items
            .iter()
            .map(|item| {
                let c = self.blind_candidate(item);
                match (c.artist.is_empty(), c.title.is_empty()) {
                    (true, true) => Some("ni artiste ni titre dans les tags".to_string()),
                    _ if !eva_on => None,
                    (true, _) => Some("pas d'artiste dans les tags".to_string()),
                    (_, true) => Some("pas de titre dans les tags".to_string()),
                    _ => match eva::count_wrong(item.guess, &c, &pool, 3) {
                        3.. => None,
                        n => Some(format!(
                            "{n} mauvaise{s} réponse{s} seulement dans la bibliothèque",
                            s = if n > 1 { "s" } else { "" }
                        )),
                    },
                }
            })
            .collect();
        self.blind.warnings = warnings;
    }

    // [BLT-27]
    fn blind_send_round(&mut self) {
        if !self.blind.eva.enabled {
            return;
        }
        let Some(run) = self.blind.run.as_ref() else {
            return;
        };
        let round = run.idx + 1;
        let Some(item) = self.blind.items.get(run.idx) else {
            return;
        };
        let target = self.blind_candidate(item);
        let guess = item.guess;
        let wrong = eva::pick_wrong(guess, &target, &self.blind_pool(), seed());
        if wrong.len() < 3 || target.artist.is_empty() || target.title.is_empty() {
            self.blind.eva_status = Some(EvaStatus {
                ok: false,
                text: format!("manche {round} non envoyée (réponses insuffisantes)"),
            });
            return;
        }
        self.eva_send(
            EvaMessage::Manche {
                deviner: guess,
                artiste: target.artist,
                titre: target.title,
                mauvaises: wrong,
                duree: self.blind.settings.extract_s,
            },
            Some(round),
        );
    }

    // [BLT-28]
    fn eva_send(&mut self, msg: EvaMessage, round: Option<usize>) {
        if !self.blind.eva.enabled {
            return;
        }
        if self.blind.eva_tx.is_none() {
            let (tx, rx) = unbounded::<EvaJob>();
            let work = self.work_tx.clone();
            let secrets = self.secrets.clone();
            let spawned = std::thread::Builder::new()
                .name("blast-eva".into())
                .spawn(move || {
                    let agent = eva::agent();
                    for job in rx {
                        let result = match secrets.get(EVA_KEY).filter(|k| !k.is_empty()) {
                            Some(k) => {
                                eva::send(&agent, &job.url, &k, &job.msg).map_err(|e| e.to_string())
                            }
                            None => Err("clé d'Eva absente".to_string()),
                        };
                        let label = job.msg.label();
                        if work
                            .send(Work::Eva {
                                label,
                                round: job.round,
                                result,
                            })
                            .is_err()
                        {
                            break;
                        }
                    }
                });
            if let Err(e) = spawned {
                self.notice("warn", format!("Eva : envoi impossible ({e})"));
                return;
            }
            self.blind.eva_tx = Some(tx);
        }
        let job = EvaJob {
            url: self.blind.eva.url.clone(),
            msg,
            round,
        };
        if let Some(tx) = &self.blind.eva_tx {
            let _ = tx.send(job);
        }
    }

    // [BLT-29]
    pub(super) fn on_eva_result(
        &mut self,
        label: &'static str,
        round: Option<usize>,
        result: Result<String, String>,
    ) {
        let status = match result {
            Ok(_) => EvaStatus {
                ok: true,
                text: match (label, round) {
                    ("manche", Some(r)) => format!("manche {r} envoyée"),
                    ("début", _) => "partie annoncée".into(),
                    ("révélation", _) => "réponse demandée".into(),
                    ("fin", _) => "partie terminée".into(),
                    (l, _) => format!("{l} envoyé"),
                },
            },
            Err(e) => {
                journal::warn(format!("Eva ({label}) : {e}"));
                self.notice("warn", format!("Eva : {e}"));
                EvaStatus { ok: false, text: e }
            }
        };
        self.blind.eva_status = Some(status);
        self.emit_blind();
    }
}

fn collect_audio(path: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if path.is_dir() {
        if depth > 4 {
            return;
        }
        if let Ok(rd) = std::fs::read_dir(path) {
            let mut list: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            list.sort();
            for p in list {
                collect_audio(&p, out, depth + 1);
            }
        }
    } else if is_audio_path(path) {
        out.push(path.to_path_buf());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(duration: Option<f64>, start: Option<f64>) -> BlindItem {
        BlindItem {
            id: 1,
            path: "/m/a.mp3".into(),
            title: "Mary on a Cross".into(),
            artist: "Ghost".into(),
            duration,
            start,
            guess: Deviner::Artiste,
        }
    }

    #[test]
    fn start_point_is_fixed_random_or_clamped() {
        assert_eq!(
            start_frame(&item(Some(240.0), Some(42.0)), 25.0, 1000, 0),
            42_000
        );
        assert_eq!(
            start_frame(&item(Some(240.0), Some(230.0)), 25.0, 1000, 0),
            215_000,
            "l'extrait tient dans le morceau"
        );
        for seed in [0, 333, 999] {
            let f = start_frame(&item(Some(240.0), None), 25.0, 1, seed);
            assert!((36..=156).contains(&f), "{f}");
        }
        assert_eq!(start_frame(&item(Some(30.0), None), 25.0, 1, 500), 0);
        assert_eq!(item(None, None).answer(), "Ghost - Mary on a Cross");
    }
}
