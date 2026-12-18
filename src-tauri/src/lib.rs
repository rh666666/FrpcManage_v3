mod config;
mod import;
mod process;
mod settings;
mod tray;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(process::ProcessManager::new())
        .setup(|app| {
            let handle = app.handle().clone();
            app.state::<process::ProcessManager>()
                .hydrate(&handle)
                .map_err(|e| Box::<dyn std::error::Error>::from(e))?;
            tray::register(app)?;
            if let Some(window) = app.get_webview_window("main") {
                tray::attach_close_handler(&window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            config::get_configs_dir,
            config::list_config_files,
            config::read_config_file,
            config::write_config_file,
            config::create_config_file,
            config::delete_config_file,
            config::rename_config_file,
            import::scan_import_source,
            import::apply_config_import,
            settings::get_settings,
            settings::set_frpc_path,
            settings::clear_frpc_path,
            settings::set_theme,
            settings::set_close_behavior,
            process::list_instances,
            process::create_instance,
            process::remove_instance,
            process::start_instance,
            process::stop_instance,
            process::restart_instance,
            process::stop_all_instances,
            process::get_instance_logs,
            process::clear_instance_logs,
            tray::open_tray_menu,
            tray::hide_tray_menu,
            tray::open_main_window,
            tray::quit_app,
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application");

    // run() 会吞掉退出码；Windows 上正常关闭还可能返回 -1。
    // 用 run_return 取回退出码，并把负值规范为成功退出。
    let exit_code = app.run_return(|app, event| {
        if let tauri::RunEvent::ExitRequested { .. } = event {
            app.state::<process::ProcessManager>().kill_all();
        }
    });
    std::process::exit(if exit_code < 0 { 0 } else { exit_code });
}
