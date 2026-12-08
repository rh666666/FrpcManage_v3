use crate::process::{InstanceStatus, ProcessManager};
use crate::settings::{read_settings, CloseBehavior};
use tauri::{
    menu::{Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, AppHandle, Manager, WebviewWindow, WindowEvent,
};

/// 托盘图标 id：刷新菜单时用它取回图标实例。
const TRAY_ID: &str = "main-tray";

/// 固定菜单项的 id。
const ID_STOP_ALL: &str = "tray:stop-all";
const ID_OPEN_MAIN: &str = "tray:open-main";
const ID_QUIT: &str = "tray:quit";

/// 实例子菜单项的 id 前缀，格式 `tray:instance:<action>:<instance-id>`。
const INSTANCE_PREFIX: &str = "tray:instance:";

/// 实例项上可执行的动作。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InstanceAction {
    Start,
    Stop,
    Restart,
}

/// 解析实例子菜单 id：`tray:instance:start:<id>` → (`Start`, `<id>`)。
fn parse_instance_menu_id(id: &str) -> Option<(InstanceAction, &str)> {
    let rest = id.strip_prefix(INSTANCE_PREFIX)?;
    let (action, instance_id) = rest.split_once(':')?;
    if instance_id.is_empty() {
        return None;
    }
    let action = match action {
        "start" => InstanceAction::Start,
        "stop" => InstanceAction::Stop,
        "restart" => InstanceAction::Restart,
        _ => return None,
    };
    Some((action, instance_id))
}

fn status_text(status: InstanceStatus) -> &'static str {
    match status {
        InstanceStatus::Running => "运行中",
        InstanceStatus::Stopped => "已停止",
        InstanceStatus::Error => "异常",
    }
}

/// 显示并聚焦主窗口。
pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// 按当前实例列表构建原生托盘菜单。
pub fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let instances = app.state::<ProcessManager>().list().unwrap_or_default();
    let mut builder = MenuBuilder::new(app);

    if instances.is_empty() {
        let empty = MenuItemBuilder::new("暂无实例").enabled(false).build(app)?;
        builder = builder.item(&empty);
    } else {
        for inst in &instances {
            let running = matches!(inst.status, InstanceStatus::Running);
            let title = format!("{}（{}）", inst.name, status_text(inst.status));

            let start =
                MenuItemBuilder::with_id(format!("{INSTANCE_PREFIX}start:{}", inst.id), "启动")
                    .enabled(!running)
                    .build(app)?;
            let stop =
                MenuItemBuilder::with_id(format!("{INSTANCE_PREFIX}stop:{}", inst.id), "停止")
                    .enabled(running)
                    .build(app)?;
            let restart =
                MenuItemBuilder::with_id(format!("{INSTANCE_PREFIX}restart:{}", inst.id), "重启")
                    .enabled(running)
                    .build(app)?;

            let submenu = SubmenuBuilder::new(app, title)
                .item(&start)
                .item(&stop)
                .item(&restart)
                .build()?;
            builder = builder.item(&submenu);
        }
    }

    let any_running = instances
        .iter()
        .any(|inst| matches!(inst.status, InstanceStatus::Running));
    let stop_all = MenuItemBuilder::with_id(ID_STOP_ALL, "全部停止")
        .enabled(any_running)
        .build(app)?;
    let open_main = MenuItemBuilder::with_id(ID_OPEN_MAIN, "打开主窗口").build(app)?;
    let quit = MenuItemBuilder::with_id(ID_QUIT, "退出").build(app)?;

    builder
        .separator()
        .item(&stop_all)
        .separator()
        .item(&open_main)
        .separator()
        .item(&quit)
        .build()
}

/// 实例列表或状态变化后重建托盘菜单，保证菜单项与实例同步。
pub fn refresh_menu(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    if let Ok(menu) = build_menu(app) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn handle_menu_event(app: &AppHandle, id: &str) {
    match id {
        ID_OPEN_MAIN => show_main_window(app),
        ID_QUIT => app.exit(0),
        ID_STOP_ALL => {
            let _ = app.state::<ProcessManager>().stop_all(app);
        }
        _ => {
            if let Some((action, instance_id)) = parse_instance_menu_id(id) {
                let manager = app.state::<ProcessManager>();
                match action {
                    InstanceAction::Start => {
                        let _ = manager.start(app, instance_id);
                    }
                    InstanceAction::Stop => {
                        let _ = manager.stop(app, instance_id);
                    }
                    InstanceAction::Restart => {
                        let _ = manager.restart(app, instance_id);
                    }
                }
            }
        }
    }
}

/// 注册系统托盘图标与原生菜单。
pub fn register(app: &App) -> Result<(), Box<dyn std::error::Error>> {
    let icon = app
        .default_window_icon()
        .ok_or("缺少窗口图标，无法创建托盘")?
        .clone();

    let menu = build_menu(app.handle())?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("FrpcManager")
        // 左键留给主窗口，右键（平台默认）弹出原生菜单
        .show_menu_on_left_click(false)
        .menu(&menu)
        .on_menu_event(|app, event| handle_menu_event(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

/// 按设置拦截主窗口关闭：最小化到托盘时阻止销毁并隐藏。
pub fn attach_close_handler(window: &WebviewWindow) {
    let app = window.app_handle().clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            let behavior = read_settings(&app)
                .map(|s| s.close_behavior)
                .unwrap_or(CloseBehavior::Quit);
            if behavior == CloseBehavior::Tray {
                api.prevent_close();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_instance_actions() {
        assert_eq!(
            parse_instance_menu_id("tray:instance:start:123-0"),
            Some((InstanceAction::Start, "123-0"))
        );
        assert_eq!(
            parse_instance_menu_id("tray:instance:stop:abc"),
            Some((InstanceAction::Stop, "abc"))
        );
        assert_eq!(
            parse_instance_menu_id("tray:instance:restart:9"),
            Some((InstanceAction::Restart, "9"))
        );
    }

    #[test]
    fn rejects_non_instance_or_malformed_ids() {
        assert_eq!(parse_instance_menu_id("tray:quit"), None);
        assert_eq!(parse_instance_menu_id("tray:instance:start:"), None);
        assert_eq!(parse_instance_menu_id("tray:instance:unknown:abc"), None);
        assert_eq!(parse_instance_menu_id("tray:instance:start"), None);
    }
}
