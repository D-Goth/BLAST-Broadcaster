use std::path::{Path, PathBuf};

use blast_aura::AuraSettings;
use blast_cast::OutputConfig;
use serde::{Deserialize, Serialize};

// [CFG-01]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioSettings {
    pub device: Option<String>,
    pub master_preset: String,
    pub deck_gain_db: [f32; 2],
    pub cue_device: Option<String>,
    pub obs_device: Option<String>,
    pub normalize: bool,
    pub normalize_lufs: f32,
}

// [CFG-31]
pub const NORMALIZE_LUFS_RANGE: (f32, f32) = (-30.0, -8.0);

impl AudioSettings {
    // [CFG-32]
    pub fn normalize_target(&self) -> Option<f32> {
        let (lo, hi) = NORMALIZE_LUFS_RANGE;
        (self.normalize && self.normalize_lufs.is_finite())
            .then(|| self.normalize_lufs.clamp(lo, hi))
    }
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            device: None,
            master_preset: "doux".into(),
            deck_gain_db: [0.0; 2],
            cue_device: None,
            obs_device: None,
            normalize: false,
            normalize_lufs: -16.0,
        }
    }
}

// [CFG-02]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceSettings {
    pub enabled: bool,
    pub input_device: Option<String>,
    pub mic_gain_db: f32,
    pub music_gain_db: f32,
    pub duck: bool,
    pub duck_db: f32,
    pub duck_attack_ms: u32,
    pub duck_release_ms: u32,
    pub low_db: f32,
    pub mid_db: f32,
    pub high_db: f32,
    pub highpass: bool,
    pub monitor: bool,
    pub preset: String,
    pub dyn_auto: bool,
    pub gate_db: f32,
    pub comp_amount: f32,
    pub custom_presets: Vec<VoicePreset>,
}

// [CFG-25]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VoicePreset {
    pub name: String,
    pub base: String,
    pub low_db: f32,
    pub mid_db: f32,
    pub high_db: f32,
    pub highpass: bool,
    pub dyn_auto: bool,
    pub gate_db: f32,
    pub comp_amount: f32,
}

impl Default for VoicePreset {
    fn default() -> Self {
        Self {
            name: String::new(),
            base: "naturel".into(),
            low_db: 0.0,
            mid_db: 0.0,
            high_db: 0.0,
            highpass: false,
            dyn_auto: true,
            gate_db: -60.0,
            comp_amount: 50.0,
        }
    }
}

// [CFG-26]
pub const CUSTOM_PRESET_PREFIX: &str = "perso:";
pub const CUSTOM_PRESETS_MAX: usize = 40;

impl VoiceSettings {
    // [CFG-27]
    pub fn sanitize(&mut self) {
        let known = |id: &str| blast_core::VOICE_PRESETS.iter().any(|(k, _)| *k == id);
        let mut seen = std::collections::HashSet::new();
        self.custom_presets.retain(|p| {
            let name = p.name.trim();
            !name.is_empty()
                && name.chars().count() <= 40
                && known(&p.base)
                && seen.insert(name.to_lowercase())
        });
        self.custom_presets.truncate(CUSTOM_PRESETS_MAX);
        for p in &mut self.custom_presets {
            p.name = p.name.trim().to_string();
        }
        let valid = match self.preset.strip_prefix(CUSTOM_PRESET_PREFIX) {
            Some(n) => self.custom_presets.iter().any(|p| p.name == n),
            None => known(&self.preset),
        };
        if !valid {
            self.preset = "naturel".into();
        }
        self.gate_db = self.gate_db.clamp(-80.0, -10.0);
        self.comp_amount = self.comp_amount.clamp(0.0, 100.0);
    }

    // [CFG-28]
    pub fn voice_params(&self) -> blast_core::VoiceParams {
        let base = match self.preset.strip_prefix(CUSTOM_PRESET_PREFIX) {
            Some(n) => self
                .custom_presets
                .iter()
                .find(|p| p.name == n)
                .map_or("naturel", |p| p.base.as_str()),
            None => self.preset.as_str(),
        };
        let mut p = blast_core::voice_preset(base);
        if !self.dyn_auto {
            blast_core::voice_dynamics(&mut p, self.gate_db, self.comp_amount);
        }
        p
    }
}

impl Default for VoiceSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            input_device: None,
            mic_gain_db: 0.0,
            music_gain_db: 0.0,
            duck: true,
            duck_db: -12.0,
            duck_attack_ms: 200,
            duck_release_ms: 800,
            low_db: 0.0,
            mid_db: 0.0,
            high_db: 0.0,
            highpass: true,
            monitor: false,
            preset: "naturel".into(),
            dyn_auto: true,
            gate_db: -60.0,
            comp_amount: 50.0,
            custom_presets: Vec::new(),
        }
    }
}

// [CFG-03]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PadConfig {
    pub index: u16,
    pub name: String,
    pub path: PathBuf,
    pub color: String,
    pub mode: String,
}

// [CFG-29]
pub const PAD_MODES: &[&str] = &["normal", "loop", "hold"];

// [CFG-30]
pub fn valid_pad_color(c: &str) -> bool {
    c.is_empty()
        || (c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit()))
}

// [CFG-04]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundboardSettings {
    pub volume_db: f32,
    pub pads: Vec<PadConfig>,
}

// [CFG-05]
pub const PAD_COUNT: u16 = 36;

// [CFG-06]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutomationSettings {
    pub rules: blast_library::SeparationRules,
    pub history_days: u32,
    pub memory_size: u32,
}

impl Default for AutomationSettings {
    fn default() -> Self {
        Self {
            rules: blast_library::SeparationRules::default(),
            history_days: 365,
            memory_size: 200,
        }
    }
}

// [CFG-11]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CategorySettings {
    pub jingle_keywords: Vec<String>,
    pub pub_keywords: Vec<String>,
    #[serde(skip)]
    pub overrides: std::sync::Arc<std::collections::HashMap<String, blast_library::Kind>>,
}

impl Default for CategorySettings {
    fn default() -> Self {
        Self {
            jingle_keywords: vec!["JINGLE".into()],
            pub_keywords: vec!["PUB".into(), "PUBLICITE".into()],
            overrides: Default::default(),
        }
    }
}

// [CFG-12]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct JingleSettings {
    pub dirs: Vec<PathBuf>,
    pub volume_db: f32,
}

impl Default for JingleSettings {
    fn default() -> Self {
        Self {
            dirs: Vec::new(),
            volume_db: 0.0,
        }
    }
}

// [CFG-07]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateSettings {
    pub check_on_start: bool,
    pub skipped: Option<String>,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self {
            check_on_start: true,
            skipped: None,
        }
    }
}

// [CFG-17]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatSettings {
    pub twitch_enabled: bool,
    pub ssn_enabled: bool,
    pub channel: String,
    pub bot_login: String,
    pub autoconnect: bool,
    pub announce: bool,
    pub cmd_np: bool,
    pub cmd_request: bool,
    pub cmd_sfx: bool,
    pub request_limit: u32,
}

impl Default for ChatSettings {
    fn default() -> Self {
        Self {
            twitch_enabled: true,
            ssn_enabled: false,
            channel: String::new(),
            bot_login: String::new(),
            autoconnect: false,
            announce: false,
            cmd_np: true,
            cmd_request: true,
            cmd_sfx: false,
            request_limit: 2,
        }
    }
}

// [CFG-08]
// [CFG-14]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LibrarySettings {
    pub dirs: Vec<PathBuf>,
}

// [CFG-13]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub glass: bool,
    pub blur: f64,
    pub opacity: f64,
    pub dim: f64,
    pub background: Option<String>,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            glass: false,
            blur: 18.0,
            opacity: 0.55,
            dim: 0.25,
            background: None,
        }
    }
}

impl AppearanceSettings {
    pub fn clamped(mut self) -> Self {
        self.blur = self.blur.clamp(0.0, 40.0);
        self.opacity = self.opacity.clamp(0.15, 0.95);
        self.dim = self.dim.clamp(0.0, 0.85);
        self
    }
}

// [CFG-15]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IceServerProfile {
    pub id: String,
    pub name: String,
    pub remote: bool,
    pub install_dir: Option<PathBuf>,
    pub exe: Option<PathBuf>,
    pub config_path: Option<PathBuf>,
    pub host: String,
    pub port: u16,
    pub https: bool,
    pub admin_user: String,
    pub autostart: bool,
    pub stop_on_exit: bool,
    pub ssh: crate::ssh::SshSettings,
}

impl Default for IceServerProfile {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: "Icecast local".into(),
            remote: false,
            install_dir: None,
            exe: None,
            config_path: None,
            host: "localhost".into(),
            port: 8000,
            https: false,
            admin_user: "admin".into(),
            autostart: false,
            stop_on_exit: false,
            ssh: crate::ssh::SshSettings::default(),
        }
    }
}

// [CFG-16]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IcecastSettings {
    pub servers: Vec<IceServerProfile>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub audio: AudioSettings,
    pub voice: VoiceSettings,
    pub soundboard: SoundboardSettings,
    pub automation: AutomationSettings,
    pub aura: AuraSettings,
    pub outputs: Vec<OutputConfig>,
    pub updates: UpdateSettings,
    pub categories: CategorySettings,
    pub jingles: JingleSettings,
    pub appearance: AppearanceSettings,
    pub library: LibrarySettings,
    pub rotation: blast_library::Rotation,
    pub icecast: IcecastSettings,
    pub chat: ChatSettings,
    pub layout: Option<String>,
    pub shortcuts: Option<Vec<Binding>>,
    pub antenna: AntennaSettings,
    pub midi: MidiSettings,
    pub voicetrack: VoiceTrackSettings,
    pub database: DatabaseSettings,
    pub aura_audio: AuraAudioSettings,
    pub blind_test: BlindTestSettings,
    pub eva: EvaSettings,
}

// [CFG-46]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlindTestSettings {
    pub extract_s: u32,
    pub mask: String,
    pub mask_title: String,
    pub reveal_delay_s: u32,
    pub wait_jingle: String,
    pub next_after_s: Option<u32>,
}

impl Default for BlindTestSettings {
    fn default() -> Self {
        Self {
            extract_s: 25,
            mask: "Qui chante ?".into(),
            mask_title: "Quel est ce titre ?".into(),
            reveal_delay_s: 15,
            wait_jingle: String::new(),
            next_after_s: Some(8),
        }
    }
}

impl BlindTestSettings {
    // [CFG-47]
    pub fn sanitize(&mut self) {
        self.extract_s = self.extract_s.clamp(20, 30);
        self.reveal_delay_s = self.reveal_delay_s.min(60);
        self.next_after_s = self.next_after_s.map(|s| s.clamp(2, 60));
        self.mask = clean_mask(&self.mask, "Qui chante ?");
        self.mask_title = clean_mask(&self.mask_title, "Quel est ce titre ?");
        self.wait_jingle = self.wait_jingle.trim().to_string();
    }
}

fn clean_mask(text: &str, fallback: &str) -> String {
    let mask: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(64)
        .collect();
    match mask.trim() {
        "" => fallback.into(),
        m => m.to_string(),
    }
}

// [CFG-48]
pub const EVA_URL: &str = "https://beta.black-lab.fr/api/eva/blast.php";

// [CFG-49]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EvaSettings {
    pub enabled: bool,
    pub url: String,
}

impl Default for EvaSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            url: EVA_URL.into(),
        }
    }
}

impl EvaSettings {
    // [CFG-50]
    pub fn validate(&mut self) -> Result<(), String> {
        self.url = self.url.trim().to_string();
        if self.url.is_empty() {
            self.url = EVA_URL.into();
        }
        if !self.url.starts_with("https://")
            || self.url.len() > 300
            || self.url.contains(char::is_whitespace)
        {
            return Err("L'adresse d'Eva doit commencer par https://.".into());
        }
        Ok(())
    }
}

// [CFG-45]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuraAudioSettings {
    pub enabled: bool,
    pub network: bool,
    pub port: u16,
}

impl Default for AuraAudioSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            network: false,
            port: blast_cast::aura_audio::DEFAULT_PORT,
        }
    }
}

// [CFG-42]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DbBackend {
    #[default]
    Sqlite,
    Mysql,
}

// [CFG-43]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DatabaseSettings {
    pub backend: DbBackend,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub tls: bool,
    pub accept_invalid_certs: bool,
}

impl Default for DatabaseSettings {
    fn default() -> Self {
        Self {
            backend: DbBackend::Sqlite,
            host: String::new(),
            port: 3306,
            database: "blast".into(),
            user: "blast".into(),
            tls: true,
            accept_invalid_certs: false,
        }
    }
}

impl DatabaseSettings {
    // [CFG-44]
    pub fn validate(&mut self) -> Result<(), String> {
        self.host = self.host.trim().to_string();
        self.database = self.database.trim().to_string();
        self.user = self.user.trim().to_string();
        if self.backend == DbBackend::Sqlite {
            return Ok(());
        }
        let ok = |s: &str| !s.is_empty() && s.len() <= 255 && !s.chars().any(char::is_control);
        if !ok(&self.host) || self.port == 0 {
            return Err("Indique l'adresse et le port du serveur MariaDB / MySQL.".into());
        }
        if !ok(&self.user) {
            return Err("Indique l'utilisateur MariaDB / MySQL.".into());
        }
        let db_ok = !self.database.is_empty()
            && self.database.len() <= 64
            && self
                .database
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
        if !db_ok {
            return Err(
                "Nom de base invalide : lettres, chiffres et _ seulement (64 au plus).".into(),
            );
        }
        Ok(())
    }

    pub fn mysql(&self, password: String) -> blast_library::MysqlConfig {
        blast_library::MysqlConfig {
            host: self.host.clone(),
            port: self.port,
            database: self.database.clone(),
            user: self.user.clone(),
            password,
            tls: self.tls,
            accept_invalid_certs: self.accept_invalid_certs,
        }
    }
}

// [CFG-41]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceTrackSettings {
    pub lead_s: f32,
    pub next_s: f32,
    pub dir: Option<String>,
}

impl Default for VoiceTrackSettings {
    fn default() -> Self {
        Self {
            lead_s: 3.0,
            next_s: 2.0,
            dir: None,
        }
    }
}

impl VoiceTrackSettings {
    pub fn sanitize(&mut self) {
        self.lead_s = self.lead_s.clamp(0.0, 30.0);
        self.next_s = self.next_s.clamp(0.0, 30.0);
        self.dir = self.dir.take().filter(|d| !d.trim().is_empty());
    }
}

// [CFG-37]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MidiSettings {
    pub input: Option<String>,
    pub output: Option<String>,
    pub leds: bool,
    pub bindings: Vec<MidiBinding>,
}

impl Default for MidiSettings {
    fn default() -> Self {
        Self {
            input: None,
            output: None,
            leds: true,
            bindings: Vec::new(),
        }
    }
}

// [CFG-38]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiBinding {
    pub action: String,
    pub kind: crate::midi::MidiKind,
    pub channel: u8,
    pub number: u8,
}

// [CFG-39]
pub const MIDI_BINDINGS_MAX: usize = 512;

impl MidiSettings {
    // [CFG-40]
    pub fn sanitize(&mut self) {
        let port = |p: &mut Option<String>| {
            *p = p
                .take()
                .map(|s| {
                    s.chars()
                        .filter(|c| !c.is_control())
                        .take(200)
                        .collect::<String>()
                })
                .filter(|s| !s.trim().is_empty());
        };
        port(&mut self.input);
        port(&mut self.output);
        let mut seen = std::collections::HashSet::new();
        self.bindings.retain(|b| {
            !b.action.is_empty()
                && b.action.len() <= 512
                && !b.action.chars().any(char::is_control)
                && b.channel < 16
                && b.number < 128
                && seen.insert((b.kind, b.channel, b.number))
        });
        self.bindings.truncate(MIDI_BINDINGS_MAX);
    }
}

// [CFG-33]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AntennaSettings {
    pub silence_enabled: bool,
    pub silence_db: f32,
    pub silence_secs: u32,
    pub silence_only_on_air: bool,
    pub silence_action: String,
    pub silence_file: Option<PathBuf>,
    pub rds_enabled: bool,
    pub rds_link: String,
    pub rds_host: String,
    pub rds_port: u16,
    pub rds_serial: String,
    pub rds_baud: u32,
    pub rds_protocol: blast_cast::rds::RdsProtocol,
    pub rds_ps: String,
    pub rds_rt: String,
    pub rds_station: String,
    pub transmitter_device: Option<String>,
}

impl Default for AntennaSettings {
    fn default() -> Self {
        Self {
            silence_enabled: false,
            silence_db: -45.0,
            silence_secs: 10,
            silence_only_on_air: true,
            silence_action: "alert".into(),
            silence_file: None,
            rds_enabled: false,
            rds_link: "tcp".into(),
            rds_host: "192.168.1.50".into(),
            rds_port: 7000,
            rds_serial: String::new(),
            rds_baud: 9600,
            rds_protocol: blast_cast::rds::RdsProtocol::Text,
            rds_ps: "BLAST".into(),
            rds_rt: "{artiste} - {titre}".into(),
            rds_station: String::new(),
            transmitter_device: None,
        }
    }
}

// [CFG-34]
pub const SILENCE_ACTIONS: &[&str] = &["alert", "next", "file"];
pub const RDS_BAUDS: &[u32] = &[1200, 2400, 4800, 9600, 19200, 38400, 57600, 115200];

impl AntennaSettings {
    // [CFG-35]
    pub fn sanitize(&mut self) -> Result<(), String> {
        self.silence_db = if self.silence_db.is_finite() {
            self.silence_db.clamp(-70.0, -20.0)
        } else {
            -45.0
        };
        self.silence_secs = self.silence_secs.clamp(2, 300);
        if !SILENCE_ACTIONS.contains(&self.silence_action.as_str()) {
            self.silence_action = "alert".into();
        }
        if self.silence_enabled && self.silence_action == "file" && self.silence_file.is_none() {
            return Err("Choisis le fichier ou la playlist de secours.".into());
        }
        if !RDS_BAUDS.contains(&self.rds_baud) {
            self.rds_baud = 9600;
        }
        if self.rds_link != "serial" {
            self.rds_link = "tcp".into();
        }
        let clip = |s: &mut String, n: usize| {
            *s = s
                .trim()
                .chars()
                .filter(|c| !c.is_control())
                .take(n)
                .collect()
        };
        clip(&mut self.rds_host, 253);
        clip(&mut self.rds_serial, 128);
        clip(&mut self.rds_ps, blast_cast::rds::PS_LEN);
        clip(&mut self.rds_rt, 128);
        clip(&mut self.rds_station, 64);
        self.transmitter_device = self
            .transmitter_device
            .take()
            .map(|d| {
                d.chars()
                    .filter(|c| !c.is_control())
                    .take(200)
                    .collect::<String>()
            })
            .filter(|d| !d.trim().is_empty());
        if self.rds_enabled {
            match self.rds_link.as_str() {
                "serial" if self.rds_serial.is_empty() => {
                    return Err("Indique le port série du codeur RDS (COM3, /dev/ttyUSB0…).".into());
                }
                "tcp" if self.rds_host.is_empty() || self.rds_port == 0 => {
                    return Err("Indique l'adresse et le port du codeur RDS.".into());
                }
                _ => {}
            }
        }
        Ok(())
    }

    // [CFG-36]
    pub fn rds_target(&self) -> Option<blast_cast::rds::RdsTarget> {
        use blast_cast::rds::RdsTarget;
        if !self.rds_enabled {
            return None;
        }
        Some(if self.rds_link == "serial" {
            RdsTarget::Serial {
                path: self.rds_serial.clone(),
                baud: self.rds_baud,
            }
        } else {
            RdsTarget::Tcp {
                host: self.rds_host.clone(),
                port: self.rds_port,
            }
        })
    }
}

// [CFG-20]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Binding {
    pub action: String,
    pub code: String,
    pub label: String,
    pub global: bool,
}

// [CFG-21]
pub fn default_shortcuts() -> Vec<Binding> {
    let bind = |action: String, code: &str, label: &str| Binding {
        action,
        code: code.into(),
        label: label.into(),
        global: false,
    };
    let mut list: Vec<Binding> = (1..=12)
        .map(|n| bind(format!("slot:{n}"), &format!("F{n}"), &format!("F{n}")))
        .collect();
    list.push(bind("ptt".into(), "Space", "Espace"));
    list.push(bind("lock".into(), "", "M"));
    for (i, d) in ["A", "B", "C"].iter().enumerate() {
        let n = i + 1;
        list.push(bind(
            format!("desk:{d}"),
            &format!("Control+Digit{n}"),
            &format!("Ctrl+{n}"),
        ));
    }
    list
}

// [CFG-22]
pub const SHORTCUTS_MAX: usize = 256;

// [CFG-23]
pub fn valid_action(action: &str) -> bool {
    const FIXED: &[&str] = &[
        "ptt",
        "lock",
        "fade",
        "automix",
        "stop_sfx",
        "desk:A",
        "desk:B",
        "desk:C",
        "deck:A:play",
        "deck:A:pause",
        "deck:B:play",
        "deck:B:pause",
    ];
    if FIXED.contains(&action) {
        return true;
    }
    if let Some(n) = action.strip_prefix("slot:") {
        return n.parse::<u8>().is_ok_and(|n| (1..=12).contains(&n));
    }
    if let Some(n) = action.strip_prefix("pad:") {
        return n.parse::<u16>().is_ok_and(|n| n < PAD_COUNT);
    }
    if let Some(n) = action.strip_prefix("obs:scene:") {
        return n.parse::<u8>().is_ok_and(|n| (1..=9).contains(&n));
    }
    if matches!(
        action,
        "blind:start"
            | "blind:reveal"
            | "blind:next"
            | "blind:stop"
            | "obs:stream"
            | "obs:record"
            | "obs:record_pause"
            | "obs:replay"
            | "obs:snap"
    ) {
        return true;
    }
    action
        .strip_prefix("jingle:")
        .is_some_and(|p| !p.is_empty() && p.len() <= 1024)
}

// [CFG-24]
pub fn valid_bindings(list: &[Binding]) -> bool {
    list.len() <= SHORTCUTS_MAX
        && list.iter().all(|b| {
            valid_action(&b.action)
                && b.code.len() <= 64
                && b.label.chars().count() <= 48
                && b.code
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '+')
                && !(b.global && b.code.is_empty())
        })
}

// [CFG-18]
pub const LAYOUT_MAX_BYTES: usize = 32 * 1024;

// [CFG-19]
pub fn valid_layout(json: &str) -> bool {
    json.len() <= LAYOUT_MAX_BYTES
        && serde_json::from_str::<serde_json::Value>(json).is_ok_and(|v| v.is_object())
}

// [CFG-09]
pub fn load(path: &Path) -> (AppConfig, Option<String>) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return (AppConfig::default(), None);
    };
    match toml::from_str(&text) {
        Ok(cfg) => (cfg, None),
        Err(e) => {
            let backup: PathBuf = path.with_extension("toml.bad");
            let _ = std::fs::rename(path, &backup);
            (
                AppConfig::default(),
                Some(format!(
                    "Réglages illisibles, remis à zéro (ancien fichier : {}) : {e}",
                    backup.display()
                )),
            )
        }
    }
}

// [CFG-10]
pub fn save(path: &Path, cfg: &AppConfig) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = toml::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("toml.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preset(name: &str, base: &str) -> VoicePreset {
        VoicePreset {
            name: name.into(),
            base: base.into(),
            ..VoicePreset::default()
        }
    }

    #[test]
    fn voice_sanitize_drops_bad_custom_presets() {
        let mut v = VoiceSettings {
            custom_presets: vec![
                preset(" Matin ", "naturel"),
                preset("matin", "naturel"),
                preset("", "naturel"),
                preset("Fantôme", "inconnu"),
            ],
            preset: "perso:Disparu".into(),
            gate_db: -200.0,
            comp_amount: 300.0,
            ..VoiceSettings::default()
        };
        v.sanitize();
        assert_eq!(v.custom_presets.len(), 1);
        assert_eq!(v.custom_presets[0].name, "Matin");
        assert_eq!(v.preset, "naturel");
        assert_eq!(v.gate_db, -80.0);
        assert_eq!(v.comp_amount, 100.0);
    }

    #[test]
    fn voice_params_follow_custom_base_and_manual_dynamics() {
        let mut v = VoiceSettings {
            custom_presets: vec![preset("Radio", "naturel")],
            preset: "perso:Radio".into(),
            dyn_auto: true,
            ..VoiceSettings::default()
        };
        assert_eq!(v.voice_params(), blast_core::voice_preset("naturel"));
        v.dyn_auto = false;
        v.gate_db = -80.0;
        v.comp_amount = 0.0;
        let p = v.voice_params();
        assert!(p.gate_db.is_none());
        assert!(p.comp.is_none());
    }

    #[test]
    fn obs_shortcut_actions_are_valid() {
        for a in [
            "obs:stream",
            "obs:record",
            "obs:record_pause",
            "obs:replay",
            "obs:snap",
            "obs:scene:1",
            "obs:scene:9",
        ] {
            assert!(valid_action(a), "{a}");
        }
        for a in ["obs:scene:0", "obs:scene:10", "obs:quit", "obs:"] {
            assert!(!valid_action(a), "{a}");
        }
    }

    #[test]
    fn normalization_target_is_clamped() {
        let mut a = AudioSettings::default();
        assert_eq!(a.normalize_target(), None);
        a.normalize = true;
        a.normalize_lufs = -50.0;
        assert_eq!(a.normalize_target(), Some(-30.0));
        a.normalize_lufs = f32::NAN;
        assert_eq!(a.normalize_target(), None);
    }

    #[test]
    fn shortcuts_default_to_f_keys_and_reject_bad_input() {
        let d = default_shortcuts();
        assert!(valid_bindings(&d));
        assert!(d.iter().any(|b| b.action == "slot:1" && b.code == "F1"));
        let b = |action: &str, code: &str, global: bool| Binding {
            action: action.into(),
            code: code.into(),
            label: "x".into(),
            global,
        };
        assert!(valid_bindings(&[b("pad:35", "Control+Alt+F13", true)]));
        assert!(valid_bindings(&[b("jingle:/home/x/top.mp3", "F14", false)]));
        assert!(!valid_bindings(&[b("pad:36", "F1", false)]));
        assert!(!valid_bindings(&[b("slot:13", "F1", false)]));
        assert!(!valid_bindings(&[b("rm -rf", "F1", false)]));
        assert!(!valid_bindings(&[b("lock", "Ctrl;F1", false)]));
        assert!(!valid_bindings(&[b("lock", "", true)]));
        assert!(!valid_bindings(&vec![
            b("lock", "F1", false);
            SHORTCUTS_MAX + 1
        ]));
    }

    #[test]
    fn only_reasonable_json_objects_are_kept_as_layouts() {
        assert!(valid_layout(r#"{"desk":"B","desks":{}}"#));
        assert!(!valid_layout("[1,2]"));
        assert!(!valid_layout("pas du json"));
        assert!(!valid_layout(&format!(
            r#"{{"x":"{}"}}"#,
            "a".repeat(LAYOUT_MAX_BYTES)
        )));
        let cfg = AppConfig {
            layout: Some(r#"{"desk":"C"}"#.into()),
            ..AppConfig::default()
        };
        let back: AppConfig = toml::from_str(&toml::to_string(&cfg).unwrap()).unwrap();
        assert_eq!(back.layout, cfg.layout);
    }

    #[test]
    fn full_config_survives_a_toml_round_trip() {
        let mut cfg = super::AppConfig::default();
        cfg.rotation.clocks.push(blast_library::Clock {
            id: "soir".into(),
            name: "Soirée".into(),
            color: "#7A5AF8".into(),
            slots: vec!["metal".into()],
            ..Default::default()
        });
        cfg.rotation
            .categories
            .push(blast_library::RotationCategory {
                id: "metal".into(),
                name: "Metal".into(),
                ..Default::default()
            });
        cfg.rotation.schedule = vec![String::new(); blast_library::SCHEDULE_SLOTS];
        cfg.rotation.schedule[5] = "soir".into();
        cfg.rotation.default_clock = Some("soir".into());
        cfg.appearance.background = Some("background-1.jpg".into());
        cfg.library.dirs.push("/musique".into());
        cfg.icecast.servers.push(super::IceServerProfile {
            id: "ice-1".into(),
            install_dir: Some("C:/Program Files/Icecast".into()),
            ..Default::default()
        });
        let text = toml::to_string_pretty(&cfg).unwrap();
        let back: super::AppConfig = toml::from_str(&text).unwrap();
        assert_eq!(back, cfg);
    }

    #[test]
    fn appearance_is_clamped() {
        let a = super::AppearanceSettings {
            blur: 500.0,
            opacity: 0.0,
            dim: 2.0,
            ..Default::default()
        }
        .clamped();
        assert_eq!((a.blur, a.opacity, a.dim), (40.0, 0.15, 0.85));
    }

    use blast_cast::ServerKind;

    #[test]
    fn round_trip_without_secrets() {
        let dir = std::env::temp_dir().join(format!("blast-cfg-{}", std::process::id()));
        let path = dir.join("config.toml");
        let cfg = AppConfig {
            outputs: vec![OutputConfig {
                id: "out-1".into(),
                kind: ServerKind::ShoutcastV2,
                ..Default::default()
            }],
            ..Default::default()
        };
        save(&path, &cfg).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.to_lowercase().contains("password"));
        let (back, warn) = load(&path);
        assert!(warn.is_none());
        assert_eq!(back, cfg);
        std::fs::write(&path, "outputs = 12").unwrap();
        let (reset, warn) = load(&path);
        assert!(warn.is_some());
        assert_eq!(reset, AppConfig::default());
        let _ = std::fs::remove_dir_all(dir);
    }
}
