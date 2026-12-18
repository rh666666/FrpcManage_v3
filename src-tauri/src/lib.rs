mod config;
mod import;
mod process;
mod settings;
mod tray;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // 必须是第一个插件：否则第二个应用实例可能在拦截前就执行了其它插件的初始化。
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // 重复启动不再创建新窗口，只唤出已经在运行的主窗口。
            let _ = tray::show_main_window(app);
        }))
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
        .expect("error while running tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { .. } = event {
                app.state::<process::ProcessManager>().kill_all();
            }
        });
}
