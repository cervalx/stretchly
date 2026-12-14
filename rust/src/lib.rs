pub mod idle;
pub mod planner;
pub mod settings;
pub mod sleep;

use chrono::{Local, Timelike};
use planner::{ActiveBreak, BreakKind, BreaksPlanner, TickEvent};
use settings::{
    load_presets_from, load_settings_from, presets_path, save_preset_to, save_settings_to,
    settings_path, AppSettings, NamedPreset,
};
use std::sync::Mutex;
use std::time::Duration;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder};

const TRAY_ID: &str = "main-tray";
const PAUSED_ICON_BYTES: &[u8] =
    include_bytes!("../../app/images/app-icons/trayMacMonochromePausedTemplate.png");

struct AppState {
    planner: Mutex<BreaksPlanner>,
    last_tray_signature: Mutex<String>,
}

fn empty_tray_icon() -> Image<'static> {
    Image::new_owned(vec![0u8; 4], 1, 1)
}

fn paused_tray_icon() -> Image<'static> {
    Image::from_bytes(PAUSED_ICON_BYTES)
        .expect("embedded paused tray icon must be valid PNG")
        .to_owned()
}

fn build_tray_menu(app: &AppHandle, planner: &BreaksPlanner) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    for (idx, line) in planner.tray_lines().into_iter().enumerate() {
        let item = MenuItem::with_id(app, format!("status-{idx}"), line, false, None::<&str>)?;
        menu.append(&item)?;
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;

    if !planner.is_paused() {
        let skip_sub = Submenu::new(app, "Skip to the next", true)?;
        if planner.settings.microbreak_enabled {
            skip_sub.append(&MenuItem::with_id(
                app,
                "skip-mini",
                "Mini break",
                true,
                None::<&str>,
            )?)?;
        }
        if planner.settings.regular_enabled {
            skip_sub.append(&MenuItem::with_id(
                app,
                "skip-regular",
                "Regular break",
                true,
                None::<&str>,
            )?)?;
        }
        if planner.settings.long_enabled {
            skip_sub.append(&MenuItem::with_id(
                app,
                "skip-long",
                "Long break",
                true,
                None::<&str>,
            )?)?;
        }
        menu.append(&skip_sub)?;

        let pause_sub = Submenu::new(app, "Pause breaks", true)?;
        pause_sub.append(&MenuItem::with_id(
            app,
            "pause-30m",
            "For 30 minutes",
            true,
            None::<&str>,
        )?)?;
        pause_sub.append(&MenuItem::with_id(
            app,
            "pause-1h",
            "For 1 hour",
            true,
            None::<&str>,
        )?)?;
        pause_sub.append(&MenuItem::with_id(
            app,
            "pause-2h",
            "For 2 hours",
            true,
            None::<&str>,
        )?)?;
        pause_sub.append(&MenuItem::with_id(
            app,
            "pause-5h",
            "For 5 hours",
            true,
            None::<&str>,
        )?)?;
        pause_sub.append(&PredefinedMenuItem::separator(app)?)?;
        pause_sub.append(&MenuItem::with_id(
            app,
            "pause-indefinitely",
            "Indefinitely",
            true,
            None::<&str>,
        )?)?;
        menu.append(&pause_sub)?;

        menu.append(&MenuItem::with_id(
            app,
            "reset",
            "Reset breaks",
            true,
            None::<&str>,
        )?)?;
    } else {
        menu.append(&MenuItem::with_id(
            app,
            "resume",
            "Resume breaks",
            true,
            None::<&str>,
        )?)?;
    }

    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(
        app,
        "preferences",
        "Preferences",
        true,
        None::<&str>,
    )?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Quit Stretchly", true, None::<&str>)?)?;
    Ok(menu)
}

fn sync_tray(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (title, tooltip, show_paused_icon, menu) = {
        let planner = state.planner.lock().unwrap();
        let title = planner.tray_title();
        let lines = planner.tray_lines();
        let tooltip = format!("Stretchly\n\n{}", lines.join("\n"));
        let sig = format!("{title}|{}|{}", planner.is_paused(), tooltip);
        {
            let mut last = state.last_tray_signature.lock().unwrap();
            if *last == sig {
                return;
            }
            *last = sig;
        }
        let show_paused = title.is_empty();
        let menu = build_tray_menu(app, &planner).ok();
        (title, tooltip, show_paused, menu)
    };

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_title(Some(&title));
        let _ = tray.set_tooltip(Some(&tooltip));
        let icon = if show_paused_icon {
            paused_tray_icon()
        } else {
            empty_tray_icon()
        };
        let _ = tray.set_icon(Some(icon));
        let _ = tray.set_icon_as_template(true);
        if let Some(m) = menu {
            let _ = tray.set_menu(Some(m));
        }
    }
}

fn close_break_windows(app: &AppHandle) {
    for (label, win) in app.webview_windows() {
        if label.starts_with("break-") {
            let _ = win.close();
        }
    }
}

fn open_break_windows(app: &AppHandle) {
    close_break_windows(app);
    let state = app.state::<AppState>();
    let (fullscreen, all_screens) = {
        let planner = state.planner.lock().unwrap();
        (planner.settings.fullscreen, planner.settings.all_screens)
    };

    let monitors = app.available_monitors().unwrap_or_default();
    let targets: Vec<_> = if all_screens && !monitors.is_empty() {
        monitors
    } else if let Ok(Some(primary)) = app.primary_monitor() {
        vec![primary]
    } else {
        monitors.into_iter().take(1).collect()
    };

    for (idx, monitor) in targets.into_iter().enumerate() {
        let scale = monitor.scale_factor();
        let pos = monitor.position();
        let size = monitor.size();
        let mon_x = pos.x as f64 / scale;
        let mon_y = pos.y as f64 / scale;
        let mon_w = size.width as f64 / scale;
        let mon_h = size.height as f64 / scale;

        let (w, h, x, y) = if fullscreen {
            (mon_w, mon_h, mon_x, mon_y)
        } else {
            let ww = (mon_w * 0.85).round();
            let hh = (mon_h * 0.85).round();
            (ww, hh, mon_x + (mon_w - ww) / 2.0, mon_y + (mon_h - hh) / 2.0)
        };

        let label = format!("break-{idx}");
        let _ = WebviewWindowBuilder::new(app, label, WebviewUrl::App("break.html".into()))
            .title("Stretchly")
            .decorations(false)
            .always_on_top(true)
            .visible_on_all_workspaces(true)
            .skip_taskbar(true)
            .resizable(false)
            .inner_size(w, h)
            .position(x, y)
            .build();
    }
}

fn open_preferences_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("preferences") {
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(
        app,
        "preferences",
        WebviewUrl::App("preferences.html".into()),
    )
    .title("Stretchly Preferences")
    .inner_size(520.0, 640.0)
    .resizable(true)
    .center()
    .build();
}

#[tauri::command]
fn get_active_break(state: State<AppState>) -> Option<ActiveBreak> {
    state.planner.lock().unwrap().active_break.clone()
}

#[tauri::command]
fn finish_break(app: AppHandle, state: State<AppState>) {
    state.planner.lock().unwrap().finish_active();
    close_break_windows(&app);
    sync_tray(&app);
}

#[tauri::command]
fn postpone_break(app: AppHandle, state: State<AppState>) -> bool {
    let ok = state.planner.lock().unwrap().postpone_active();
    if ok {
        close_break_windows(&app);
        sync_tray(&app);
    }
    ok
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> AppSettings {
    state.planner.lock().unwrap().settings.clone()
}

#[tauri::command]
fn save_settings(app: AppHandle, state: State<AppState>, settings: AppSettings) -> Result<(), String> {
    save_settings_to(&settings_path(), &settings)?;
    state.planner.lock().unwrap().update_settings(settings);
    sync_tray(&app);
    Ok(())
}

#[tauri::command]
fn list_presets() -> Vec<NamedPreset> {
    load_presets_from(&presets_path())
}

#[tauri::command]
fn save_preset(name: String, settings: AppSettings) -> Result<Vec<NamedPreset>, String> {
    save_preset_to(&presets_path(), name, settings)
}

#[tauri::command]
fn trigger_test_break(app: AppHandle, state: State<AppState>, kind: String) {
    let break_kind = match kind.as_str() {
        "regular" => BreakKind::Regular,
        "long" => BreakKind::Long,
        _ => BreakKind::Mini,
    };
    let hour = Local::now().hour();
    state.planner.lock().unwrap().skip_to(break_kind, hour);
    open_break_windows(&app);
    sync_tray(&app);
}

pub fn run() {
    let initial_settings = load_settings_from(&settings_path());
    let planner = BreaksPlanner::new(initial_settings);

    let app = tauri::Builder::default()
        .manage(AppState {
            planner: Mutex::new(planner),
            last_tray_signature: Mutex::new(String::new()),
        })
        .invoke_handler(tauri::generate_handler![
            get_active_break,
            finish_break,
            postpone_break,
            get_settings,
            save_settings,
            list_presets,
            save_preset,
            trigger_test_break,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle().clone();
            let menu = {
                let state = handle.state::<AppState>();
                let planner = state.planner.lock().unwrap();
                build_tray_menu(&handle, &planner)?
            };

            TrayIconBuilder::with_id(TRAY_ID)
                .icon(empty_tray_icon())
                .icon_as_template(true)
                .menu(&menu)
                .on_menu_event(|app, event| {
                    let state = app.state::<AppState>();
                    let hour = Local::now().hour();
                    match event.id.as_ref() {
                        "skip-mini" => {
                            state.planner.lock().unwrap().skip_to(BreakKind::Mini, hour);
                            open_break_windows(app);
                        }
                        "skip-regular" => {
                            state.planner.lock().unwrap().skip_to(BreakKind::Regular, hour);
                            open_break_windows(app);
                        }
                        "skip-long" => {
                            state.planner.lock().unwrap().skip_to(BreakKind::Long, hour);
                            open_break_windows(app);
                        }
                        "pause-30m" => {
                            state.planner.lock().unwrap().pause_manual(Some(1800));
                            close_break_windows(app);
                        }
                        "pause-1h" => {
                            state.planner.lock().unwrap().pause_manual(Some(3600));
                            close_break_windows(app);
                        }
                        "pause-2h" => {
                            state.planner.lock().unwrap().pause_manual(Some(7200));
                            close_break_windows(app);
                        }
                        "pause-5h" => {
                            state.planner.lock().unwrap().pause_manual(Some(18000));
                            close_break_windows(app);
                        }
                        "pause-indefinitely" => {
                            state.planner.lock().unwrap().pause_manual(None);
                            close_break_windows(app);
                        }
                        "resume" => {
                            state.planner.lock().unwrap().resume();
                        }
                        "reset" => {
                            state.planner.lock().unwrap().reset();
                            close_break_windows(app);
                        }
                        "preferences" => {
                            open_preferences_window(app);
                        }
                        "quit" => {
                            app.exit(0);
                        }
                        _ => {}
                    }
                    sync_tray(app);
                })
                .build(app)?;

            sync_tray(&handle);

            let tick_handle = handle.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(1));
                let idle_sec = idle::system_idle_seconds();
                let hour = Local::now().hour();
                let ev = {
                    let state = tick_handle.state::<AppState>();
                    let mut planner = state.planner.lock().unwrap();
                    planner.tick(idle_sec, hour)
                };
                match ev {
                    TickEvent::StartBreak => {
                        let h = tick_handle.clone();
                        let _ = tick_handle.run_on_main_thread(move || {
                            open_break_windows(&h);
                            sync_tray(&h);
                        });
                    }
                    TickEvent::FinishBreak => {
                        let h = tick_handle.clone();
                        let _ = tick_handle.run_on_main_thread(move || {
                            close_break_windows(&h);
                            sync_tray(&h);
                        });
                    }
                    TickEvent::None => {
                        let h = tick_handle.clone();
                        let _ = tick_handle.run_on_main_thread(move || {
                            sync_tray(&h);
                        });
                    }
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Stretchly");

    app.run(|_app_handle, event| {
        if let RunEvent::ExitRequested { api, code, .. } = event {
            if code.is_none() {
                api.prevent_exit();
            }
        }
    });
}
