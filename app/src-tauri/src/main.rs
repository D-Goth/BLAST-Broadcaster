#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod config;
mod controller;
mod database;
mod eva;
mod hotkeys;
mod icecast;
mod journal;
mod midi;
mod playlist;
mod secrets;
mod ssh;
mod themes;
mod update;
mod virtual_mic;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tauri::Manager;

// [APP-01]
fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let paths = app.path();
    let log_path = paths
        .app_log_dir()
        .map(|d| d.join("blast.log"))
        .unwrap_or_else(|_| PathBuf::from("blast.log"));
    if let Err(e) = journal::init(&log_path) {
        eprintln!("journal {} : {e}", log_path.display());
    }
    let config_path = paths
        .app_config_dir()
        .map(|d| d.join("config.toml"))
        .unwrap_or_else(|_| PathBuf::from("blast-config.toml"));
    let db_path = paths
        .app_data_dir()
        .map(|d| d.join("blast.db"))
        .unwrap_or_else(|_| PathBuf::from("blast.db"));
    let (cfg, warning) = config::load(&config_path);
    if let Some(w) = &warning {
        journal::warn(w);
    }
    let secrets = Arc::new(secrets::Secrets::default());
    let cfg_midi = cfg.midi.clone();
    let lib_info = database::SharedLibInfo::default();
    let tx = controller::spawn(
        app.handle().clone(),
        secrets.clone(),
        cfg.clone(),
        warning,
        db_path.clone(),
        lib_info.clone(),
    )?;
    let files: Vec<PathBuf> = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .collect();
    if !files.is_empty() {
        let _ = tx.send(controller::UiCommand::AddPaths {
            paths: files,
            index: None,
            queue: false,
        });
    }
    let data_dir = db_path
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let config_dir = config_path
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    app.manage(api::App {
        tx,
        config: Mutex::new(cfg),
        config_path,
        db_path,
        secrets,
        lib_info,
        ice: icecast::IceManager::new(data_dir, config_dir),
    });
    app.manage(hotkeys::Hotkeys::default());
    let midi = midi::Midi::default();
    let _ = midi.open(
        app.handle(),
        cfg_midi.input.as_deref(),
        cfg_midi.output.as_deref(),
    );
    app.manage(midi);
    if let Some(state) = app.try_state::<api::App>() {
        let bindings = state.shortcuts();
        hotkeys::apply(app.handle(), &bindings);
    }
    icecast::autostart(app.handle());
    Ok(())
}

// [APP-02]
fn main() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(window_flags())
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(hotkeys::on_shortcut)
                .build(),
        )
        .setup(setup)
        .invoke_handler(tauri::generate_handler![
            api::blast,
            api::themes,
            api::themes_dir,
            api::get_settings,
            api::save_output,
            api::delete_output,
            api::test_output,
            api::save_aura,
            api::save_antenna,
            api::midi_ports,
            api::save_midi,
            api::midi_send,
            api::test_rds,
            api::save_chat,
            api::save_deck_gains,
            api::deck_cover,
            api::deck_wave,
            api::save_voicetrack,
            api::save_database,
            api::test_database,
            api::copy_to_mysql,
            api::database_script,
            api::reset_window,
            api::save_aura_audio,
            api::save_blind_test,
            api::save_eva,
            api::test_eva,
            api::test_aura,
            api::save_audio,
            api::save_voice,
            api::save_input,
            api::save_pad,
            api::clear_pad,
            api::save_sfx_volume,
            api::save_automation,
            api::save_categories,
            api::save_jingles,
            api::export_history,
            api::save_master_preset,
            api::app_info,
            api::check_update,
            api::install_update,
            api::save_layout,
            api::save_pad_style,
            api::save_shortcuts,
            api::hotkey_status,
            api::save_updates,
            api::open_link,
            api::open_folder,
            api::get_appearance,
            api::save_appearance,
            api::set_background,
            api::clear_background,
            api::save_library_dirs,
            api::save_rotation,
            api::rotation_counts,
            icecast::ice_list,
            icecast::ice_detect,
            icecast::ice_save_server,
            icecast::ice_delete_server,
            icecast::ice_status,
            icecast::ice_power,
            icecast::ice_get_config,
            icecast::ice_save_config,
            icecast::ice_test_ssh,
            icecast::ice_adopt_config,
            icecast::ice_new_config,
            icecast::ice_listeners,
            icecast::ice_admin,
            icecast::ice_log,
            icecast::ice_link_output,
            icecast::ice_open_web
        ])
        .build(tauri::generate_context!());
    match result {
        Ok(app) => app.run(on_event),
        Err(e) => {
            journal::error(format!("arrêt anormal : {e}"));
            eprintln!("BLAST Broadcaster : {e}");
            std::process::exit(1);
        }
    }
}

// [APP-44]
fn on_event(handle: &tauri::AppHandle, event: tauri::RunEvent) {
    if matches!(event, tauri::RunEvent::Exit) {
        prepare_exit(handle);
    }
}

// [APP-68]
pub(crate) fn window_flags() -> tauri_plugin_window_state::StateFlags {
    use tauri_plugin_window_state::StateFlags;
    StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED
}

// [APP-49]
pub(crate) fn prepare_exit(handle: &tauri::AppHandle) {
    use tauri_plugin_window_state::AppHandleExt;
    let _ = handle.save_window_state(window_flags());
    let Some(state) = handle.try_state::<api::App>() else {
        return;
    };
    let servers = state
        .config
        .lock()
        .map(|c| c.icecast.servers.clone())
        .unwrap_or_default();
    state.ice.stop_on_exit(&servers);
    let (done, wait) = crossbeam_channel::bounded(1);
    if state
        .tx
        .send(controller::UiCommand::Shutdown { done })
        .is_ok()
    {
        let _ = wait.recv_timeout(std::time::Duration::from_secs(5));
    }
}
