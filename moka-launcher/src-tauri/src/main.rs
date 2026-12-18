// Moka launcher: drives the LMB engine (bin\launch.ps1) with VODKA-style detailed settings.
// The window and its look come from VODKA's launcher; everything it runs is Moka's own.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod lmb_ini;
mod lmb_log;
mod moka_checks;
mod moka_install;
mod moka_launch;
mod moka_profiles;
mod moka_saves;
mod moka_shaders;
mod moka_system;
mod moka_mods;
mod moka_game;
mod moka_bindings;
mod moka_runtimes;
mod moka_save_import;
mod moka_shortcut;
mod moka_update;
mod moka_window;

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            moka_window::restore(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                if let Some(main) = window.app_handle().get_webview_window(window.label()) {
                    moka_window::remember(&main);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            moka_install::moka_inspect_install,
            moka_install::moka_own_install,
            moka_install::moka_set_game_dir,
            moka_launch::moka_play,
            moka_shaders::moka_prepare_shaders,
            moka_checks::moka_pc_checks,
            moka_checks::moka_gpu_vram_mb,
            moka_system::moka_system,
            moka_system::moka_runtimes,
            moka_runtimes::moka_runtime_packages,
            moka_runtimes::moka_runtime_install,
            moka_system::moka_system_fix,
            moka_system::moka_nv_profile_write,
            moka_system::moka_open_folder,
            moka_mods::moka_mods_list,
            moka_mods::moka_mods_toggle,
            moka_mods::moka_mods_open,
            moka_game::moka_game_status,
            moka_game::moka_stop,
            moka_game::moka_diagnostics,
            moka_shortcut::moka_desktop_shortcut,
            moka_update::moka_update_check,
            moka_update::moka_open_release,
            moka_bindings::moka_bindings_get,
            moka_bindings::moka_bindings_set,
            moka_save_import::moka_saves_sources,
            moka_save_import::moka_saves_resolve,
            moka_save_import::moka_saves_preview,
            moka_save_import::moka_saves_import,
            moka_saves::moka_saves_list,
            moka_saves::moka_saves_backup,
            moka_saves::moka_saves_restore,
            lmb_log::moka_last_session,
            lmb_log::moka_log_tail,
            moka_profiles::profiles_get,
            moka_profiles::profiles_try,
            moka_profiles::profiles_back,
            moka_profiles::profiles_copy,
            moka_profiles::profiles_edit,
            moka_profiles::profiles_save_as,
            moka_profiles::profiles_select_saved,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Moka launcher");
}
