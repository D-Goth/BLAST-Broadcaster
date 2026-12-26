use std::time::{Duration, Instant};

use blast_cast::rds::{render_radiotext, RdsSender, RdsStatus};
use serde::Serialize;

use super::commands::Deck;
use super::{Controller, Work};
use crate::config::AntennaSettings;
use crate::journal;

pub const EV_ANTENNA: &str = "blast://antenna";

// [CTL-199]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SilenceStep {
    Sound,
    Silent(u64),
    Fire,
    Recovered,
}

// [CTL-200]
#[derive(Debug, Default)]
pub struct SilenceWatch {
    since: Option<Instant>,
    fired: bool,
}

impl SilenceWatch {
    pub fn feed(
        &mut self,
        level_db: f32,
        threshold_db: f32,
        after: Duration,
        now: Instant,
    ) -> SilenceStep {
        if level_db > threshold_db {
            self.since = None;
            return if std::mem::take(&mut self.fired) {
                SilenceStep::Recovered
            } else {
                SilenceStep::Sound
            };
        }
        let since = *self.since.get_or_insert(now);
        let quiet = now.saturating_duration_since(since);
        if quiet >= after && !self.fired {
            self.fired = true;
            return SilenceStep::Fire;
        }
        SilenceStep::Silent(quiet.as_secs())
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

// [CTL-201]
#[derive(Debug, Clone, Serialize, Default)]
pub struct AntennaView {
    pub silence: &'static str,
    pub silent_secs: u64,
    pub rds: &'static str,
    pub rds_detail: String,
    pub rds_text: String,
    pub transmitter: Option<String>,
    pub transmitter_error: Option<String>,
}

// [CTL-202]
#[derive(Default)]
pub struct AntennaState {
    pub settings: AntennaSettings,
    watch: SilenceWatch,
    rds: Option<RdsSender>,
    rds_key: Option<(blast_cast::rds::RdsTarget, blast_cast::rds::RdsProtocol)>,
    pub rescue_after_scan: bool,
    pub view: AntennaView,
}

impl AntennaState {
    pub fn new(settings: AntennaSettings) -> Self {
        Self {
            settings,
            view: AntennaView {
                silence: "off",
                rds: "off",
                ..AntennaView::default()
            },
            ..Self::default()
        }
    }
}

impl Controller {
    // [CTL-203]
    pub(super) fn apply_antenna(&mut self, settings: AntennaSettings) {
        let key = settings.rds_target().map(|t| (t, settings.rds_protocol));
        if key != self.antenna.rds_key {
            self.antenna.rds = None;
            self.antenna.view.rds = "off";
            self.antenna.view.rds_detail.clear();
            if let Some((target, protocol)) = key.clone() {
                let tx = self.work_tx.clone();
                self.antenna.rds = Some(RdsSender::start(target, protocol, move |s| {
                    let _ = tx.send(Work::Rds(s));
                }));
                self.antenna.view.rds = "connecting";
            }
            self.antenna.rds_key = key;
        }
        if !settings.silence_enabled {
            self.antenna.watch.reset();
        }
        self.antenna.settings = settings;
        self.antenna.view.rds_text.clear();
        self.update_rds();
        self.emit_antenna();
    }

    // [CTL-204]
    pub(super) fn update_rds(&mut self) {
        let Some(rds) = &self.antenna.rds else {
            return;
        };
        let s = &self.antenna.settings;
        let side = self.on_air_side();
        let m = &self.decks[side].meta;
        let blind = self.blind.output_text();
        let (artist, title) = if let Some(t) = blind.as_deref() {
            ("", t)
        } else if self.is_playing(side) && m.kind == blast_library::Kind::Morceau {
            (m.artist.as_str(), m.title.as_str())
        } else {
            ("", "")
        };
        let station = if s.rds_station.trim().is_empty() {
            s.rds_ps.as_str()
        } else {
            s.rds_station.as_str()
        };
        let rt = render_radiotext(&s.rds_rt, artist, title, station);
        if rt != self.antenna.view.rds_text {
            rds.set(&s.rds_ps, &rt);
            self.antenna.view.rds_text = rt;
        }
    }

    // [CTL-205]
    pub(super) fn on_rds_status(&mut self, s: RdsStatus) {
        let v = &mut self.antenna.view;
        match s {
            RdsStatus::Connecting => v.rds = "connecting",
            RdsStatus::Connected => {
                v.rds = "connected";
                v.rds_detail.clear();
            }
            RdsStatus::Sent(_) => {
                v.rds = "connected";
                v.rds_detail.clear();
            }
            RdsStatus::Error(e) => {
                if v.rds != "error" || v.rds_detail != e {
                    journal::warn(format!("RDS : {e}"));
                }
                v.rds = "error";
                v.rds_detail = e;
            }
        }
        self.emit_antenna();
    }

    // [CTL-206]
    pub(super) fn check_silence(&mut self) {
        let s = &self.antenna.settings;
        if !s.silence_enabled || (s.silence_only_on_air && !self.cast.casting) {
            if self.antenna.view.silence != "off" {
                self.antenna.watch.reset();
                self.antenna.view.silence = "off";
                self.antenna.view.silent_secs = 0;
                self.emit_antenna();
            }
            return;
        }
        let peak = self.peak[0].max(self.peak[1]);
        let level = if peak > 0.0 {
            20.0 * peak.log10()
        } else {
            -120.0
        };
        let after = Duration::from_secs(u64::from(s.silence_secs));
        let step = self
            .antenna
            .watch
            .feed(level, s.silence_db, after, Instant::now());
        let before = (self.antenna.view.silence, self.antenna.view.silent_secs);
        match step {
            SilenceStep::Sound => {
                self.antenna.view.silence = "watching";
                self.antenna.view.silent_secs = 0;
            }
            SilenceStep::Silent(n) => {
                if self.antenna.view.silence != "alarm" {
                    self.antenna.view.silence = if n >= 1 { "silent" } else { "watching" };
                }
                self.antenna.view.silent_secs = n;
            }
            SilenceStep::Fire => {
                self.antenna.view.silence = "alarm";
                self.silence_alarm();
            }
            SilenceStep::Recovered => {
                self.antenna.view.silence = "watching";
                self.antenna.view.silent_secs = 0;
                self.notice("info", "Le son est revenu à l'antenne.");
            }
        }
        if before != (self.antenna.view.silence, self.antenna.view.silent_secs) {
            self.emit_antenna();
        }
    }

    // [CTL-207]
    fn silence_alarm(&mut self) {
        let secs = self.antenna.settings.silence_secs;
        let action = self.antenna.settings.silence_action.clone();
        let what = match action.as_str() {
            "next" => "titre suivant lancé",
            "file" => "secours lancé",
            _ => "intervention nécessaire",
        };
        self.notice(
            "error",
            format!("Silence à l'antenne depuis {secs} s : {what}."),
        );
        let off_air = Deck::from_index(1 - self.on_air_side());
        match action.as_str() {
            "next" => self.fade_or_fetch(off_air),
            "file" => match self.antenna.settings.silence_file.clone() {
                Some(path) if path.exists() => {
                    self.antenna.rescue_after_scan = true;
                    self.scan(vec![path], Some(0), None, true);
                }
                Some(path) => {
                    self.notice("error", format!("Secours introuvable : {}", path.display()));
                    self.fade_or_fetch(off_air);
                }
                None => self.fade_or_fetch(off_air),
            },
            _ => {}
        }
    }

    // [CTL-208]
    pub(super) fn rescue_if_pending(&mut self) {
        if std::mem::take(&mut self.antenna.rescue_after_scan) {
            let off_air = Deck::from_index(1 - self.on_air_side());
            self.fade_or_fetch(off_air);
        }
    }

    // [CTL-209]
    pub(super) fn emit_antenna(&self) {
        let mut v = self.antenna.view.clone();
        if let Some(e) = self.engine.as_ref() {
            let (name, error) = e.air_output(super::AIR_TRANSMITTER);
            v.transmitter = name.map(String::from);
            v.transmitter_error = error.map(String::from);
        }
        self.emit(EV_ANTENNA, &v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_fires_once_then_recovers() {
        let mut w = SilenceWatch::default();
        let t0 = Instant::now();
        let after = Duration::from_secs(10);
        assert_eq!(w.feed(-20.0, -45.0, after, t0), SilenceStep::Sound);
        assert_eq!(w.feed(-60.0, -45.0, after, t0), SilenceStep::Silent(0));
        assert_eq!(
            w.feed(-60.0, -45.0, after, t0 + Duration::from_secs(4)),
            SilenceStep::Silent(4)
        );
        assert_eq!(
            w.feed(-60.0, -45.0, after, t0 + Duration::from_secs(10)),
            SilenceStep::Fire
        );
        assert_eq!(
            w.feed(-60.0, -45.0, after, t0 + Duration::from_secs(30)),
            SilenceStep::Silent(30)
        );
        assert_eq!(
            w.feed(-10.0, -45.0, after, t0 + Duration::from_secs(31)),
            SilenceStep::Recovered
        );
        assert_eq!(
            w.feed(-10.0, -45.0, after, t0 + Duration::from_secs(32)),
            SilenceStep::Sound
        );
    }

    #[test]
    fn a_short_dip_does_not_fire() {
        let mut w = SilenceWatch::default();
        let t0 = Instant::now();
        let after = Duration::from_secs(10);
        w.feed(-60.0, -45.0, after, t0);
        w.feed(-30.0, -45.0, after, t0 + Duration::from_secs(9));
        assert_eq!(
            w.feed(-60.0, -45.0, after, t0 + Duration::from_secs(12)),
            SilenceStep::Silent(0)
        );
    }
}
