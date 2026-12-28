use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use blast_aura::AuraSettings;
use blast_cast::OutputConfig;
use crossbeam_channel::Sender;
use serde::Serialize;
use tauri::Manager;

use crate::config::{
    self, AppConfig, AppearanceSettings, AudioSettings, AutomationSettings, CategorySettings,
    JingleSettings, PadConfig, SoundboardSettings, VoiceSettings, PAD_COUNT,
};
use crate::controller::UiCommand;
use crate::secrets::{output_key, Secrets, Stored, AURA_KEY};
use crate::{journal, themes, update};
use blast_library::{HistoryStore, Kind};

// [APP-03]
pub struct App {
    pub tx: Sender<UiCommand>,
    pub config: Mutex<AppConfig>,
    pub config_path: PathBuf,
    pub db_path: PathBuf,
    pub secrets: Arc<Secrets>,
    pub lib_info: crate::database::SharedLibInfo,
    pub ice: crate::icecast::IceManager,
}

// [APP-04]
#[derive(Serialize)]
pub struct OutputView {
    #[serde(flatten)]
    cfg: OutputConfig,
    has_password: bool,
}

// [APP-05]
#[derive(Serialize)]
pub struct SettingsView {
    outputs: Vec<OutputView>,
    aura: AuraSettings,
    aura_has_password: bool,
    chat: crate::config::ChatSettings,
    chat_has_token: bool,
    ssn_has_session: bool,
    audio: AudioSettings,
    automation: AutomationSettings,
    categories: CategorySettings,
    jingles: JingleSettings,
    library_dirs: Vec<PathBuf>,
    rotation: blast_library::Rotation,
    library: Option<crate::database::LibInfo>,
    database: crate::config::DatabaseSettings,
    database_has_password: bool,
    aura_audio: crate::config::AuraAudioSettings,
    blind_test: crate::config::BlindTestSettings,
    eva: crate::config::EvaSettings,
    eva_has_key: bool,
    db_path: String,
    voice: VoiceSettings,
    soundboard: SoundboardSettings,
    devices: Vec<String>,
    default_device: Option<String>,
    input_devices: Vec<String>,
    virtual_mic: bool,
    default_input: Option<String>,
    voice_presets: Vec<(&'static str, &'static str)>,
    master_presets: Vec<(&'static str, &'static str)>,
    secret_store: String,
    config_path: String,
    layout: Option<String>,
    shortcuts: Vec<crate::config::Binding>,
    antenna: crate::config::AntennaSettings,
    midi: crate::config::MidiSettings,
    voicetrack: crate::config::VoiceTrackSettings,
    warning: Option<String>,
}

// [APP-06]
impl App {
    fn view(&self, warning: Option<String>) -> SettingsView {
        let cfg = self.config.lock().map(|c| c.clone()).unwrap_or_default();
        SettingsView {
            outputs: cfg
                .outputs
                .iter()
                .map(|o| OutputView {
                    has_password: self.secrets.has(&output_key(&o.id)),
                    cfg: o.clone(),
                })
                .collect(),
            aura_has_password: self.secrets.has(AURA_KEY),
            chat_has_token: self.secrets.has(crate::secrets::CHAT_KEY),
            ssn_has_session: self.secrets.has(crate::secrets::SSN_KEY),
            shortcuts: cfg
                .shortcuts
                .clone()
                .unwrap_or_else(crate::config::default_shortcuts),
            antenna: cfg.antenna.clone(),
            midi: cfg.midi.clone(),
            voicetrack: cfg.voicetrack.clone(),
            layout: cfg
                .layout
                .clone()
                .filter(|l| crate::config::valid_layout(l)),
            chat: cfg.chat.clone(),
            aura: cfg.aura,
            audio: cfg.audio,
            automation: cfg.automation,
            categories: cfg.categories,
            jingles: cfg.jingles,
            library_dirs: cfg.library.dirs,
            rotation: cfg.rotation,
            library: self.lib_info.lock().ok().map(|i| i.clone()),
            database: cfg.database.clone(),
            aura_audio: cfg.aura_audio.clone(),
            blind_test: cfg.blind_test.clone(),
            eva: cfg.eva.clone(),
            eva_has_key: self.secrets.has(crate::secrets::EVA_KEY),
            database_has_password: self.secrets.has(crate::secrets::DB_KEY),
            db_path: self.db_path.display().to_string(),
            voice: cfg.voice,
            soundboard: cfg.soundboard,
            devices: blast_core::engine::list_output_devices().unwrap_or_default(),
            default_device: blast_core::engine::default_output_device(),
            input_devices: blast_core::engine::list_input_devices().unwrap_or_default(),
            virtual_mic: crate::virtual_mic::available(),
            default_input: blast_core::engine::default_input_device(),
            voice_presets: blast_core::VOICE_PRESETS.to_vec(),
            master_presets: blast_core::MASTER_PRESETS.to_vec(),
            secret_store: self.secrets.store_label(),
            config_path: self.config_path.display().to_string(),
            warning,
        }
    }

    pub(crate) fn shortcuts(&self) -> Vec<crate::config::Binding> {
        self.config
            .lock()
            .ok()
            .and_then(|c| c.shortcuts.clone())
            .unwrap_or_else(crate::config::default_shortcuts)
    }

    pub(crate) fn commit(&self, edit: impl FnOnce(&mut AppConfig)) -> Result<(), String> {
        let mut cfg = self.config.lock().map_err(|e| e.to_string())?;
        edit(&mut cfg);
        config::save(&self.config_path, &cfg)?;
        let _ = self.tx.send(UiCommand::Config(Box::new(cfg.clone())));
        Ok(())
    }

    pub(crate) fn store_password(&self, key: &str, password: Option<String>) -> Option<String> {
        let pw = password.filter(|p| !p.is_empty())?;
        match self.secrets.set(key, &pw) {
            Stored::Keyring => None,
            Stored::Memory(e) => Some(format!(
                "Mot de passe gardé en mémoire pour cette session seulement : le trousseau du système est indisponible ({e})."
            )),
        }
    }
}

// [APP-07]
#[tauri::command]
pub fn blast(state: tauri::State<'_, App>, cmd: UiCommand) -> Result<(), String> {
    state.tx.send(cmd).map_err(|e| e.to_string())
}

// [APP-08]
#[tauri::command]
pub fn themes(app: tauri::AppHandle) -> Vec<serde_json::Value> {
    let dir = app.path().app_config_dir().ok().map(|d| d.join("themes"));
    themes::list(dir.as_deref())
}

// [APP-09]
#[tauri::command]
pub fn themes_dir(app: tauri::AppHandle) -> Option<String> {
    let dir = app.path().app_config_dir().ok()?.join("themes");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.to_string_lossy().into_owned())
}

// [APP-10]
#[tauri::command]
pub fn get_settings(state: tauri::State<'_, App>) -> SettingsView {
    state.view(None)
}

// [APP-11]
#[tauri::command]
pub fn save_output(
    state: tauri::State<'_, App>,
    mut output: OutputConfig,
    password: Option<String>,
) -> Result<SettingsView, String> {
    output.validate()?;
    if output.id.is_empty() {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        output.id = format!("out-{n}");
    }
    let warning = state.store_password(&output_key(&output.id), password);
    let saved = output.clone();
    state.commit(
        move |cfg| match cfg.outputs.iter_mut().find(|o| o.id == saved.id) {
            Some(o) => *o = saved,
            None => cfg.outputs.push(saved),
        },
    )?;
    Ok(state.view(warning))
}

// [APP-12]
#[tauri::command]
pub fn delete_output(state: tauri::State<'_, App>, id: String) -> Result<SettingsView, String> {
    state.secrets.delete(&output_key(&id));
    state.commit(|cfg| cfg.outputs.retain(|o| o.id != id))?;
    Ok(state.view(None))
}

// [APP-13]
#[tauri::command]
pub async fn test_output(
    state: tauri::State<'_, App>,
    output: OutputConfig,
    password: Option<String>,
) -> Result<String, String> {
    output.validate()?;
    let pw = password
        .filter(|p| !p.is_empty())
        .or_else(|| state.secrets.get(&output_key(&output.id)))
        .ok_or("Saisis le mot de passe de la source.")?;
    tauri::async_runtime::spawn_blocking(move || {
        blast_cast::test_output(&output, &pw, 44_100).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

// [APP-14]
#[tauri::command]
pub fn save_aura(
    state: tauri::State<'_, App>,
    aura: AuraSettings,
    password: Option<String>,
) -> Result<SettingsView, String> {
    if aura.host.trim().is_empty() || aura.port == 0 {
        return Err("Indique l'adresse et le port du serveur WebSocket.".into());
    }
    let mut aura = aura;
    if !blast_aura::AURA_TARGETS
        .iter()
        .any(|(k, _, _)| *k == aura.target)
    {
        aura.target = "obs".into();
    }
    let warning = state.store_password(AURA_KEY, password);
    state.commit(move |cfg| cfg.aura = aura)?;
    Ok(state.view(warning))
}

// [APP-45]
#[tauri::command]
pub fn save_chat(
    state: tauri::State<'_, App>,
    chat: crate::config::ChatSettings,
    token: Option<String>,
    forget_token: Option<bool>,
    ssn_session: Option<String>,
) -> Result<SettingsView, String> {
    if forget_token.unwrap_or(false) {
        state.secrets.delete(crate::secrets::CHAT_KEY);
    }
    let mut warning = state.store_password(
        crate::secrets::CHAT_KEY,
        token.map(|t| t.trim().trim_start_matches("oauth:").to_string()),
    );
    let session = ssn_session.map(|s| blast_live::ssn::session_id(&s));
    if let Some(w) = state.store_password(crate::secrets::SSN_KEY, session) {
        warning = Some(w);
    }
    if chat.ssn_enabled && !state.secrets.has(crate::secrets::SSN_KEY) {
        return Err(
            "Colle ton identifiant de session Social Stream Ninja pour activer cette source."
                .into(),
        );
    }
    state.commit(move |cfg| cfg.chat = chat)?;
    Ok(state.view(warning))
}

// [APP-46]
#[tauri::command]
pub fn save_deck_gains(state: tauri::State<'_, App>, gains: [f32; 2]) -> Result<(), String> {
    state.commit(move |cfg| cfg.audio.deck_gain_db = gains.map(|g| (g * 2.0).round() / 2.0))
}

// [APP-47]
#[tauri::command]
pub async fn deck_cover(
    state: tauri::State<'_, App>,
    deck: crate::controller::Deck,
) -> Result<tauri::ipc::Response, String> {
    let (reply, rx) = crossbeam_channel::bounded(1);
    state
        .tx
        .send(UiCommand::Cover { deck, reply })
        .map_err(|e| e.to_string())?;
    let cover = tauri::async_runtime::spawn_blocking(move || {
        rx.recv_timeout(std::time::Duration::from_secs(2))
            .ok()
            .flatten()
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(tauri::ipc::Response::new(
        cover.map(|c| c.data.clone()).unwrap_or_default(),
    ))
}

// [APP-61]
#[tauri::command]
pub async fn deck_wave(
    state: tauri::State<'_, App>,
    deck: crate::controller::Deck,
) -> Result<tauri::ipc::Response, String> {
    let (reply, rx) = crossbeam_channel::bounded(1);
    state
        .tx
        .send(UiCommand::Wave { deck, reply })
        .map_err(|e| e.to_string())?;
    let peaks = tauri::async_runtime::spawn_blocking(move || {
        rx.recv_timeout(std::time::Duration::from_secs(2))
            .ok()
            .flatten()
            .and_then(|t| t.waveform())
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(tauri::ipc::Response::new(peaks.unwrap_or_default()))
}

// [APP-15]
#[tauri::command]
pub async fn test_aura(
    state: tauri::State<'_, App>,
    aura: AuraSettings,
    password: Option<String>,
) -> Result<String, String> {
    let pw = password
        .filter(|p| !p.is_empty())
        .or_else(|| state.secrets.get(AURA_KEY));
    tauri::async_runtime::spawn_blocking(move || {
        blast_aura::test_connection(&aura, pw.as_deref())
            .map(|i| {
                format!(
                    "Connecté à {} {} (obs-websocket {}){}",
                    i.app,
                    i.obs_version,
                    i.websocket_version,
                    if i.platform.is_empty() {
                        String::new()
                    } else {
                        format!(" sur {}", i.platform)
                    }
                )
            })
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

// [APP-16]
#[tauri::command]
pub fn save_audio(
    state: tauri::State<'_, App>,
    device: Option<String>,
    cue_device: Option<String>,
    obs_device: Option<String>,
    normalize: bool,
    normalize_lufs: f32,
) -> Result<SettingsView, String> {
    let device = device.filter(|d| !d.is_empty());
    let cue_device = cue_device.filter(|d| !d.is_empty());
    let obs_device = obs_device
        .map(|d| {
            d.chars()
                .filter(|c| !c.is_control())
                .take(200)
                .collect::<String>()
        })
        .filter(|d| !d.trim().is_empty());
    let (lo, hi) = crate::config::NORMALIZE_LUFS_RANGE;
    let normalize_lufs = if normalize_lufs.is_finite() {
        normalize_lufs.clamp(lo, hi)
    } else {
        -16.0
    };
    state.commit(move |cfg| {
        cfg.audio.device = device;
        cfg.audio.cue_device = cue_device;
        cfg.audio.obs_device = obs_device;
        cfg.audio.normalize = normalize;
        cfg.audio.normalize_lufs = normalize_lufs;
    })?;
    Ok(state.view(Some(
        "Les nouvelles sorties audio seront utilisées au prochain démarrage de BLAST.".into(),
    )))
}

// [APP-17]
#[tauri::command]
pub fn save_voice(state: tauri::State<'_, App>, voice: VoiceSettings) -> Result<(), String> {
    state.commit(move |cfg| {
        let VoiceSettings {
            enabled,
            input_device,
            ..
        } = cfg.voice.clone();
        cfg.voice = VoiceSettings {
            enabled,
            input_device,
            ..voice
        };
        cfg.voice.sanitize();
    })
}

// [APP-18]
#[tauri::command]
pub fn save_input(
    state: tauri::State<'_, App>,
    enabled: bool,
    device: Option<String>,
) -> Result<SettingsView, String> {
    let device = device.filter(|d| !d.is_empty());
    state.commit(move |cfg| {
        cfg.voice.enabled = enabled;
        cfg.voice.input_device = device;
    })?;
    Ok(state.view(Some(
        "Le nouveau micro sera utilisé au prochain démarrage de BLAST.".into(),
    )))
}

// [APP-19]
#[tauri::command]
pub fn save_pad(state: tauri::State<'_, App>, pad: PadConfig) -> Result<(), String> {
    if pad.index >= PAD_COUNT {
        return Err("Pad inexistant.".into());
    }
    if !pad.path.is_file() {
        return Err(format!("Fichier introuvable : {}", pad.path.display()));
    }
    let mut pad = pad;
    if pad.name.trim().is_empty() {
        pad.name = pad
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
    }
    state.commit(move |cfg| {
        if let Some(old) = cfg.soundboard.pads.iter().find(|p| p.index == pad.index) {
            if pad.color.is_empty() {
                pad.color = old.color.clone();
            }
            if pad.mode.is_empty() {
                pad.mode = old.mode.clone();
            }
        }
        cfg.soundboard.pads.retain(|p| p.index != pad.index);
        cfg.soundboard.pads.push(pad);
        cfg.soundboard.pads.sort_by_key(|p| p.index);
    })
}

// [APP-55]
#[tauri::command]
pub fn save_pad_style(
    state: tauri::State<'_, App>,
    index: u16,
    mode: String,
    color: String,
) -> Result<(), String> {
    if !crate::config::PAD_MODES.contains(&mode.as_str()) || !crate::config::valid_pad_color(&color)
    {
        return Err("Réglage de pad invalide.".into());
    }
    state.commit(move |cfg| {
        if let Some(p) = cfg.soundboard.pads.iter_mut().find(|p| p.index == index) {
            p.mode = mode;
            p.color = color;
        }
    })
}

// [APP-20]
#[tauri::command]
pub fn clear_pad(state: tauri::State<'_, App>, index: u16) -> Result<(), String> {
    state.commit(move |cfg| cfg.soundboard.pads.retain(|p| p.index != index))
}

// [APP-21]
#[tauri::command]
pub fn save_sfx_volume(state: tauri::State<'_, App>, volume_db: f32) -> Result<(), String> {
    state.commit(move |cfg| cfg.soundboard.volume_db = volume_db.clamp(-60.0, 6.0))
}

// [APP-22]
#[tauri::command]
pub fn save_master_preset(state: tauri::State<'_, App>, preset: String) -> Result<(), String> {
    if !blast_core::MASTER_PRESETS
        .iter()
        .any(|(id, _)| *id == preset)
    {
        return Err(format!("Préréglage inconnu : {preset}"));
    }
    state.commit(move |cfg| cfg.audio.master_preset = preset)
}

// [APP-23]
#[tauri::command]
pub fn save_automation(
    state: tauri::State<'_, App>,
    automation: AutomationSettings,
) -> Result<SettingsView, String> {
    if automation.memory_size == 0 || automation.memory_size > 5000 {
        return Err(
            "La mémoire de l'historique doit être comprise entre 1 et 5000 passages.".into(),
        );
    }
    state.commit(move |cfg| cfg.automation = automation)?;
    Ok(state.view(None))
}

// [APP-31]
#[tauri::command]
pub fn save_categories(
    state: tauri::State<'_, App>,
    categories: CategorySettings,
) -> Result<SettingsView, String> {
    let clean = |list: Vec<String>| -> Vec<String> {
        list.into_iter()
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
            .collect()
    };
    let categories = CategorySettings {
        jingle_keywords: clean(categories.jingle_keywords),
        pub_keywords: clean(categories.pub_keywords),
        ..Default::default()
    };
    state.commit(move |cfg| cfg.categories = categories)?;
    Ok(state.view(None))
}

// [APP-32]
#[tauri::command]
pub fn save_jingles(
    state: tauri::State<'_, App>,
    dirs: Option<Vec<PathBuf>>,
    volume_db: Option<f32>,
) -> Result<(), String> {
    if let Some(d) = &dirs {
        if let Some(missing) = d.iter().find(|p| !p.is_dir()) {
            return Err(format!("Dossier introuvable : {}", missing.display()));
        }
    }
    state.commit(move |cfg| {
        if let Some(d) = dirs {
            cfg.jingles.dirs = d;
        }
        if let Some(v) = volume_db {
            cfg.jingles.volume_db = v.clamp(-60.0, 6.0);
        }
    })
}

// [APP-24]
#[tauri::command]
pub fn export_history(
    state: tauri::State<'_, App>,
    path: String,
    kind: Option<String>,
    from: Option<i64>,
    to: Option<i64>,
) -> Result<usize, String> {
    let kind = match kind.as_deref() {
        None | Some("") | Some("all") => None,
        Some(k) => Some(Kind::parse(k).ok_or_else(|| format!("Catégorie inconnue : {k}"))?),
    };
    let (reply, rx) = crossbeam_channel::bounded(1);
    state
        .tx
        .send(UiCommand::HistoryRows {
            from: from.unwrap_or(0),
            to: to.unwrap_or(i64::MAX),
            kind,
            reply,
        })
        .map_err(|e| e.to_string())?;
    let rows = rx
        .recv_timeout(std::time::Duration::from_secs(60))
        .map_err(|_| "La base n'a pas répondu à temps.".to_string())??;
    let csv = blast_library::history_csv(&rows, |t| {
        chrono::DateTime::from_timestamp(t, 0)
            .map(|d| {
                d.with_timezone(&chrono::Local)
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string()
            })
            .unwrap_or_default()
    });
    let mut path = PathBuf::from(path);
    if path.extension().is_none() {
        path.set_extension("csv");
    }
    std::fs::write(&path, csv).map_err(|e| e.to_string())?;
    Ok(rows.len())
}

// [APP-25]
#[derive(Serialize)]
pub struct AppInfo {
    version: &'static str,
    repository: String,
    releases: String,
    log_path: Option<String>,
    config_dir: Option<String>,
    updates: config::UpdateSettings,
    platform: &'static str,
    installer: Option<&'static str>,
}

// [APP-26]
#[tauri::command]
pub fn app_info(state: tauri::State<'_, App>) -> AppInfo {
    let updates = state
        .config
        .lock()
        .map(|c| c.updates.clone())
        .unwrap_or_default();
    AppInfo {
        version: update::CURRENT,
        repository: format!("https://github.com/{}", update::REPO),
        releases: update::releases_page(),
        log_path: journal::path().map(|p| p.display().to_string()),
        config_dir: state.config_path.parent().map(|p| p.display().to_string()),
        updates,
        platform: std::env::consts::OS,
        installer: update::installer(),
    }
}

// [APP-27]
#[tauri::command]
pub async fn check_update(
    state: tauri::State<'_, App>,
    automatic: bool,
) -> Result<Option<update::UpdateInfo>, String> {
    let skipped = state
        .config
        .lock()
        .ok()
        .and_then(|c| c.updates.skipped.clone());
    let info = tauri::async_runtime::spawn_blocking(update::check)
        .await
        .map_err(|e| e.to_string())?;
    match info {
        Ok(info) => {
            journal::info(format!(
                "mise à jour : version {} en ligne, {} installée",
                info.latest.as_deref().unwrap_or("aucune"),
                info.current
            ));
            let hidden = automatic && (!info.newer || info.latest == skipped);
            Ok((!hidden).then_some(info))
        }
        Err(e) => {
            journal::warn(format!("mise à jour : {e}"));
            if automatic {
                Ok(None)
            } else {
                Err(e)
            }
        }
    }
}

// [APP-51]
#[tauri::command]
pub fn save_layout(state: tauri::State<'_, App>, layout: String) -> Result<(), String> {
    if !crate::config::valid_layout(&layout) {
        return Err("Disposition invalide.".into());
    }
    state.commit(move |cfg| cfg.layout = Some(layout))
}

// [APP-52]
#[derive(Serialize)]
pub struct HotkeyStatus {
    bindings: Vec<crate::config::Binding>,
    errors: Vec<String>,
    wayland: bool,
}

// [APP-53]
#[tauri::command]
pub fn save_shortcuts(
    app: tauri::AppHandle,
    state: tauri::State<'_, App>,
    bindings: Option<Vec<crate::config::Binding>>,
) -> Result<HotkeyStatus, String> {
    if bindings
        .as_deref()
        .is_some_and(|b| !crate::config::valid_bindings(b))
    {
        return Err("Raccourcis invalides.".into());
    }
    let effective = bindings
        .clone()
        .unwrap_or_else(crate::config::default_shortcuts);
    crate::hotkeys::apply(&app, &effective);
    state.commit(move |cfg| cfg.shortcuts = bindings)?;
    Ok(hotkey_status(app, state))
}

// [APP-54]
#[tauri::command]
pub fn hotkey_status(app: tauri::AppHandle, state: tauri::State<'_, App>) -> HotkeyStatus {
    HotkeyStatus {
        bindings: state.shortcuts(),
        errors: crate::hotkeys::errors(&app),
        wayland: crate::hotkeys::wayland(),
    }
}

// [APP-48]
#[tauri::command]
pub async fn install_update(
    app: tauri::AppHandle,
    state: tauri::State<'_, App>,
) -> Result<(), String> {
    use tauri::Emitter;
    use tauri_plugin_updater::UpdaterExt;
    if update::installer().is_none() {
        return Err("Cette copie de BLAST a été compilée depuis les sources : mets-la à jour avec git pull et le script d'installation.".into());
    }
    let busy = |state: &tauri::State<'_, App>| -> Result<(), String> {
        let (reply, rx) = crossbeam_channel::bounded(1);
        state
            .tx
            .send(UiCommand::Busy { reply })
            .map_err(|e| e.to_string())?;
        match rx.recv_timeout(std::time::Duration::from_secs(2)) {
            Ok(Some(why)) => Err(format!(
                "Mise à jour refusée : {why}. Réessaie une fois hors antenne."
            )),
            _ => Ok(()),
        }
    };
    busy(&state)?;
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| format!("Vérification impossible : {e}"))?
        .ok_or("BLAST est déjà à jour.")?;
    journal::info(format!(
        "mise à jour : téléchargement de la version {}",
        update.version
    ));
    let mut done = 0usize;
    let mut shown = 0usize;
    let progress = app.clone();
    let bytes = update
        .download(
            move |chunk, total| {
                done += chunk;
                if done - shown >= 256 * 1024 || total.is_some_and(|t| done as u64 >= t) {
                    shown = done;
                    let _ = progress.emit(EV_UPDATE_PROGRESS, (done as u64, total));
                }
            },
            || {},
        )
        .await
        .map_err(|e| format!("Téléchargement interrompu : {e}"))?;
    busy(&state)?;
    journal::info(format!(
        "mise à jour : installation de la version {}",
        update.version
    ));
    crate::prepare_exit(&app);
    update
        .install(bytes)
        .map_err(|e| format!("Installation impossible : {e}"))?;
    app.restart()
}

// [APP-50]
pub const EV_UPDATE_PROGRESS: &str = "blast://update-progress";

// [APP-28]
#[tauri::command]
pub fn save_updates(
    state: tauri::State<'_, App>,
    check_on_start: Option<bool>,
    skip: Option<String>,
) -> Result<(), String> {
    state.commit(move |cfg| {
        if let Some(v) = check_on_start {
            cfg.updates.check_on_start = v;
        }
        if skip.is_some() {
            cfg.updates.skipped = skip;
        }
    })
}

// [APP-29]
#[tauri::command]
pub fn open_link(url: String) -> Result<(), String> {
    let allowed = format!("https://github.com/{}", update::REPO);
    if url != allowed && !url.starts_with(&format!("{allowed}/")) {
        return Err("Lien non autorisé.".into());
    }
    open::that_detached(&url).map_err(|e| e.to_string())
}

// [APP-30]
#[tauri::command]
pub fn open_folder(state: tauri::State<'_, App>, which: String) -> Result<(), String> {
    let dir = match which.as_str() {
        "config" => state.config_path.parent().map(PathBuf::from),
        "log" => journal::path().and_then(|p| p.parent().map(PathBuf::from)),
        _ => None,
    }
    .ok_or("Dossier inconnu.")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    open::that_detached(&dir).map_err(|e| e.to_string())
}

// [APP-33]
const IMAGE_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "avif"];
// [APP-34]
const MAX_IMAGE_BYTES: u64 = 40 * 1024 * 1024;

// [APP-35]
#[derive(Serialize)]
pub struct AppearanceView {
    settings: AppearanceSettings,
    image: Option<String>,
}

impl App {
    fn config_dir(&self) -> PathBuf {
        self.config_path
            .parent()
            .map(PathBuf::from)
            .unwrap_or_default()
    }

    // [APP-36]
    fn appearance_view(&self) -> AppearanceView {
        let settings = self
            .config
            .lock()
            .map(|c| c.appearance.clone())
            .unwrap_or_default();
        let image = settings
            .background
            .as_ref()
            .map(|name| self.config_dir().join(name))
            .filter(|p| p.is_file())
            .map(|p| p.display().to_string());
        AppearanceView { settings, image }
    }

    fn remove_backgrounds(&self, keep: Option<&str>) {
        let Ok(dir) = std::fs::read_dir(self.config_dir()) else {
            return;
        };
        for e in dir.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with("background-") && Some(name.as_str()) != keep {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

// [APP-37]
#[tauri::command]
pub fn get_appearance(state: tauri::State<'_, App>) -> AppearanceView {
    state.appearance_view()
}

// [APP-38]
#[tauri::command]
pub fn save_appearance(
    state: tauri::State<'_, App>,
    appearance: AppearanceSettings,
) -> Result<AppearanceView, String> {
    let appearance = appearance.clamped();
    state.commit(move |cfg| {
        cfg.appearance = AppearanceSettings {
            background: cfg.appearance.background.clone(),
            ..appearance
        }
    })?;
    Ok(state.appearance_view())
}

// [APP-39]
#[tauri::command]
pub fn set_background(
    state: tauri::State<'_, App>,
    path: PathBuf,
) -> Result<AppearanceView, String> {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .filter(|e| IMAGE_EXTENSIONS.contains(&e.as_str()))
        .ok_or("Format d'image non pris en charge (JPEG, PNG, WebP ou AVIF).")?;
    let size = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
    if size > MAX_IMAGE_BYTES {
        return Err("Image trop lourde (40 Mo au maximum).".into());
    }
    let name = format!("background-{}.{ext}", crate::controller::now_ms());
    let dir = state.config_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::copy(&path, dir.join(&name)).map_err(|e| e.to_string())?;
    let keep = name.clone();
    state.commit(move |cfg| {
        cfg.appearance.background = Some(name);
        cfg.appearance.glass = true;
    })?;
    state.remove_backgrounds(Some(&keep));
    Ok(state.appearance_view())
}

// [APP-40]
#[tauri::command]
pub fn clear_background(state: tauri::State<'_, App>) -> Result<AppearanceView, String> {
    state.commit(|cfg| cfg.appearance.background = None)?;
    state.remove_backgrounds(None);
    Ok(state.appearance_view())
}

// [APP-41]
#[tauri::command]
pub fn save_library_dirs(
    state: tauri::State<'_, App>,
    dirs: Vec<PathBuf>,
) -> Result<SettingsView, String> {
    if let Some(missing) = dirs.iter().find(|p| !p.is_dir()) {
        return Err(format!("Dossier introuvable : {}", missing.display()));
    }
    state.commit(move |cfg| cfg.library.dirs = dirs)?;
    Ok(state.view(None))
}

// [APP-42]
#[tauri::command]
pub fn save_rotation(
    state: tauri::State<'_, App>,
    rotation: blast_library::Rotation,
) -> Result<SettingsView, String> {
    rotation.validate()?;
    let mut rotation = rotation;
    rotation
        .schedule
        .resize(blast_library::SCHEDULE_SLOTS, String::new());
    state.commit(move |cfg| cfg.rotation = rotation)?;
    Ok(state.view(None))
}

// [APP-43]
#[tauri::command]
pub async fn rotation_counts(
    state: tauri::State<'_, App>,
    rules: Vec<blast_library::CategoryRule>,
) -> Result<Vec<[usize; 2]>, String> {
    let (reply, rx) = crossbeam_channel::bounded(1);
    state
        .tx
        .send(UiCommand::RotationTracks { reply })
        .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let tracks = rx
            .recv_timeout(std::time::Duration::from_secs(10))
            .map_err(|e| e.to_string())?;
        let lists: blast_library::PlaylistSets = rules
            .iter()
            .flat_map(|r| r.playlists.iter())
            .map(|p| {
                let set = crate::playlist::read_m3u(std::path::Path::new(p))
                    .iter()
                    .map(|t| blast_library::path_key(&t.to_string_lossy()))
                    .collect();
                (blast_library::path_key(p), set)
            })
            .collect();
        let now = chrono::Utc::now().timestamp();
        Ok(rules
            .iter()
            .map(|r| {
                let hits: Vec<_> = tracks
                    .iter()
                    .filter(|t| r.matches_with(t, &lists))
                    .collect();
                let rested = hits.iter().filter(|t| r.rested(t, now)).count();
                [hits.len(), rested]
            })
            .collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

// [APP-56]
#[tauri::command]
pub fn save_antenna(
    state: tauri::State<'_, App>,
    antenna: crate::config::AntennaSettings,
) -> Result<SettingsView, String> {
    let mut antenna = antenna;
    antenna.sanitize()?;
    state.commit(move |cfg| cfg.antenna = antenna)?;
    Ok(state.view(None))
}

// [APP-63]
#[tauri::command]
pub fn save_database(
    state: tauri::State<'_, App>,
    database: crate::config::DatabaseSettings,
    password: Option<String>,
) -> Result<SettingsView, String> {
    let mut database = database;
    database.validate()?;
    let warning = state.store_password(crate::secrets::DB_KEY, password);
    state.commit(move |cfg| cfg.database = database)?;
    Ok(state.view(warning))
}

// [APP-64]
fn mysql_config(
    state: &App,
    database: crate::config::DatabaseSettings,
    password: Option<String>,
) -> Result<blast_library::MysqlConfig, String> {
    let mut database = database;
    database.backend = crate::config::DbBackend::Mysql;
    database.validate()?;
    let password = password
        .filter(|p| !p.is_empty())
        .or_else(|| state.secrets.get(crate::secrets::DB_KEY))
        .unwrap_or_default();
    Ok(database.mysql(password))
}

// [APP-65]
#[tauri::command]
pub async fn test_database(
    state: tauri::State<'_, App>,
    database: crate::config::DatabaseSettings,
    password: Option<String>,
) -> Result<String, String> {
    let cfg = mysql_config(&state, database, password)?;
    tauri::async_runtime::spawn_blocking(move || {
        let store = blast_library::MysqlStore::connect(&cfg, std::time::Duration::from_secs(5))
            .map_err(|e| e.to_string())?;
        let stats = store.stats().map_err(|e| e.to_string())?;
        Ok(format!(
            "Connecté : {}, tables prêtes ({} titres, {} diffusions).",
            store.server_version(),
            stats.tracks,
            stats.plays
        ))
    })
    .await
    .map_err(|e| e.to_string())?
}

// [APP-66]
#[tauri::command]
pub async fn copy_to_mysql(
    state: tauri::State<'_, App>,
    database: crate::config::DatabaseSettings,
    password: Option<String>,
) -> Result<String, String> {
    let cfg = mysql_config(&state, database, password)?;
    let db_path = state.db_path.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let local = blast_library::SqliteStore::open(&db_path).map_err(|e| e.to_string())?;
        let mut remote =
            blast_library::MysqlStore::connect(&cfg, std::time::Duration::from_secs(5))
                .map_err(|e| e.to_string())?;
        let now = chrono::Utc::now().timestamp();
        blast_library::copy_store(&local, &mut remote, now).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())??;
    let _ = state.tx.send(UiCommand::LibraryReload);
    Ok(format!(
        "Copie terminée : {} titres envoyés, {} diffusions ajoutées (celles déjà présentes sont ignorées).",
        result.0, result.1
    ))
}

// [APP-67]
#[tauri::command]
pub fn database_script() -> &'static str {
    blast_library::MYSQL_SCRIPT
}

// [APP-69]
#[tauri::command]
pub fn reset_window(window: tauri::WebviewWindow) -> Result<(), String> {
    use tauri_plugin_window_state::AppHandleExt;
    let app = window.app_handle();
    if let Ok(dir) = app.path().app_config_dir() {
        let _ = std::fs::remove_file(dir.join(app.filename()));
    }
    let _ = window.unmaximize();
    window
        .set_size(tauri::LogicalSize::new(1280.0, 820.0))
        .and_then(|_| window.center())
        .map_err(|e| e.to_string())
}

// [APP-71]
#[tauri::command]
pub fn save_blind_test(
    state: tauri::State<'_, App>,
    blind_test: crate::config::BlindTestSettings,
) -> Result<SettingsView, String> {
    let mut blind_test = blind_test;
    blind_test.sanitize();
    state.commit(move |cfg| cfg.blind_test = blind_test)?;
    Ok(state.view(None))
}

// [APP-72]
#[tauri::command]
pub fn save_eva(
    state: tauri::State<'_, App>,
    eva: crate::config::EvaSettings,
    key: Option<String>,
) -> Result<SettingsView, String> {
    let mut eva = eva;
    eva.validate()?;
    let key = key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty());
    let warning = state.store_password(crate::secrets::EVA_KEY, key);
    if eva.enabled && !state.secrets.has(crate::secrets::EVA_KEY) {
        return Err(
            "Collez la clé créée dans la page d'Eva (onglet « Blind test ») pour activer l'envoi."
                .into(),
        );
    }
    state.commit(move |cfg| cfg.eva = eva)?;
    Ok(state.view(warning))
}

// [APP-73]
#[tauri::command]
pub async fn test_eva(
    state: tauri::State<'_, App>,
    eva: crate::config::EvaSettings,
    key: Option<String>,
) -> Result<String, String> {
    let mut eva = eva;
    eva.validate()?;
    let key = key
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
        .or_else(|| state.secrets.get(crate::secrets::EVA_KEY))
        .ok_or("Aucune clé d'Eva enregistrée.")?;
    tauri::async_runtime::spawn_blocking(move || crate::eva::test_key(&eva.url, &key))
        .await
        .map_err(|e| e.to_string())?
}

// [APP-70]
#[tauri::command]
pub fn save_aura_audio(
    state: tauri::State<'_, App>,
    aura_audio: crate::config::AuraAudioSettings,
) -> Result<SettingsView, String> {
    if aura_audio.port < 1024 {
        return Err("Choisis un port entre 1024 et 65535.".into());
    }
    if aura_audio.enabled && aura_audio.network && !state.secrets.has(AURA_KEY) {
        return Err(
            "En réseau, LENS se connecte avec le mot de passe Aura : enregistre-le d'abord ci-dessus."
                .into(),
        );
    }
    state.commit(move |cfg| cfg.aura_audio = aura_audio)?;
    Ok(state.view(None))
}

// [APP-62]
#[tauri::command]
pub fn save_voicetrack(
    state: tauri::State<'_, App>,
    voicetrack: crate::config::VoiceTrackSettings,
) -> Result<SettingsView, String> {
    let mut voicetrack = voicetrack;
    voicetrack.sanitize();
    state.commit(move |cfg| cfg.voicetrack = voicetrack)?;
    Ok(state.view(None))
}

// [APP-57]
#[tauri::command]
pub async fn test_rds(antenna: crate::config::AntennaSettings) -> Result<String, String> {
    let mut a = antenna;
    a.rds_enabled = true;
    a.sanitize()?;
    let target = a.rds_target().ok_or("Codeur RDS non configuré.")?;
    let station = if a.rds_station.is_empty() {
        a.rds_ps.clone()
    } else {
        a.rds_station.clone()
    };
    let rt = blast_cast::rds::render_radiotext(&a.rds_rt, "BLAST", "Test RDS", &station);
    let protocol = a.rds_protocol;
    let ps = a.rds_ps.clone();
    let sent = rt.clone();
    tauri::async_runtime::spawn_blocking(move || {
        blast_cast::rds::send_once(&target, protocol, &ps, &rt)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(format!("Envoyé au codeur : « {sent} »"))
}

// [APP-58]
#[tauri::command]
pub fn midi_ports(midi: tauri::State<'_, crate::midi::Midi>) -> crate::midi::MidiPorts {
    midi.ports()
}

// [APP-59]
#[tauri::command]
pub fn save_midi(
    app: tauri::AppHandle,
    state: tauri::State<'_, App>,
    midi: tauri::State<'_, crate::midi::Midi>,
    settings: crate::config::MidiSettings,
) -> Result<SettingsView, String> {
    let mut settings = settings;
    settings.sanitize();
    let warning = midi
        .open(&app, settings.input.as_deref(), settings.output.as_deref())
        .err();
    state.commit(move |cfg| cfg.midi = settings)?;
    Ok(state.view(warning))
}

// [APP-60]
#[tauri::command]
pub fn midi_send(
    midi: tauri::State<'_, crate::midi::Midi>,
    msgs: Vec<crate::midi::MidiMsg>,
) -> Result<(), String> {
    if msgs.len() > 256 {
        return Err("trop de messages MIDI".into());
    }
    midi.send(&msgs)
}
