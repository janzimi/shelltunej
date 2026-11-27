#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use shelltune_core::{load_config, save_config, AppConfig, AppPaths};
use shelltune_interop::{enable_window_controls, force_redraw, system_language, windows_version};
use std::time::Duration;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use tao::window::{ResizeDirection, Window, WindowBuilder};
use wry::{WebContext, WebView, WebViewBuilder};

const HTML_TEMPLATE: &str = include_str!("../../../assets/ui/index.html");
const CSS_SOURCE: &str = include_str!("../../../assets/ui/styles.css");
const JS_SOURCE: &str = include_str!("../../../assets/ui/app.js");

struct UiState {
    // Drop order is critical: WebView must drop before Window and WebContext.
    webview: WebView,
    window: Window,
    _web_context: WebContext,
}

#[derive(Serialize)]
struct InitialState {
    config: AppConfig,
    system_language: &'static str,
    config_path: String,
    is_portable: bool,
    is_win11: bool,
    os_build: u32,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcMessage {
    Ready,
    Drag,
    ResizeStart { dir: String },
    Minimize,
    ToggleMaximize,
    Close,
    SaveConfig { config: AppConfig },
}

enum AppEvent {
    Ipc(IpcMessage),
    ShowFallback,
}

fn parse_resize_dir(dir: &str) -> Option<ResizeDirection> {
    match dir {
        "n" => Some(ResizeDirection::North),
        "s" => Some(ResizeDirection::South),
        "e" => Some(ResizeDirection::East),
        "w" => Some(ResizeDirection::West),
        "ne" => Some(ResizeDirection::NorthEast),
        "nw" => Some(ResizeDirection::NorthWest),
        "se" => Some(ResizeDirection::SouthEast),
        "sw" => Some(ResizeDirection::SouthWest),
        _ => None,
    }
}

fn build_html(state: &InitialState) -> String {
    let json = serde_json::to_string(state)
        .unwrap_or_else(|_| "{}".to_string())
        .replace("</", "<\\/");

    HTML_TEMPLATE
        .replace("/*__CSS__*/", CSS_SOURCE)
        .replace("/*__JS__*/", JS_SOURCE)
        .replace("__INITIAL_STATE__", &json)
}

fn main() {
    let paths = AppPaths::resolve();
    let config = load_config(&paths);
    let win_info = windows_version();

    let initial_state = InitialState {
        config,
        system_language: system_language(),
        config_path: paths.config_file.to_string_lossy().into_owned(),
        is_portable: paths.is_portable,
        is_win11: win_info.is_win11,
        os_build: win_info.build,
    };

    let html = build_html(&initial_state);

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("ShellTuneJ")
        .with_inner_size(LogicalSize::new(960.0, 620.0))
        .with_min_inner_size(LogicalSize::new(820.0, 520.0))
        .with_decorations(false)
        .with_transparent(true)
        .with_undecorated_shadow(false)
        .with_resizable(true)
        .with_visible(false)
        .build(&event_loop)
        .expect("failed to create window");

    enable_window_controls(window.hwnd());

    let mut web_context = WebContext::new(Some(paths.webview_dir.clone()));

    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_html(html)
        .with_transparent(true)
        .with_ipc_handler(move |req| {
            if let Ok(msg) = serde_json::from_str::<IpcMessage>(req.body()) {
                let _ = ipc_proxy.send_event(AppEvent::Ipc(msg));
            }
        })
        .build(&window)
        .expect("failed to create webview");

    let fallback_proxy = proxy.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(4000));
        let _ = fallback_proxy.send_event(AppEvent::ShowFallback);
    });

    let mut ui = Some(UiState {
        webview,
        window,
        _web_context: web_context,
    });
    let mut shown = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        let Some(state) = ui.as_ref() else {
            return;
        };

        match event {
            Event::UserEvent(AppEvent::ShowFallback) => {
                if !shown {
                    state.window.set_visible(true);
                    force_redraw(state.window.hwnd());
                    shown = true;
                }
            }
            Event::UserEvent(AppEvent::Ipc(msg)) => match msg {
                IpcMessage::Ready => {
                    if !shown {
                        state.window.set_visible(true);
                        force_redraw(state.window.hwnd());
                        shown = true;
                    }
                }
                IpcMessage::Drag => {
                    let _ = state.window.drag_window();
                }
                IpcMessage::ResizeStart { dir } => {
                    if let Some(direction) = parse_resize_dir(&dir) {
                        let _ = state.window.drag_resize_window(direction);
                    }
                }
                IpcMessage::Minimize => {
                    state.window.set_minimized(true);
                }
                IpcMessage::ToggleMaximize => {
                    let next = !state.window.is_maximized();
                    state.window.set_maximized(next);
                    let _ = state
                        .webview
                        .evaluate_script(&format!("window.__setMaximized({next})"));
                }
                IpcMessage::Close => {
                    *control_flow = ControlFlow::Exit;
                }
                IpcMessage::SaveConfig { config } => {
                    let _ = save_config(&paths, &config);
                }
            },
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(size),
                ..
            } => {
                if size.width > 0 && size.height > 0 {
                    let is_max = state.window.is_maximized();
                    let _ = state
                        .webview
                        .evaluate_script(&format!("window.__setMaximized({is_max})"));
                    let _ = state.webview.set_visible(true);
                    force_redraw(state.window.hwnd());
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                if !state.window.is_minimized() {
                    let _ = state.webview.set_visible(true);
                    force_redraw(state.window.hwnd());
                }
            }
            Event::LoopDestroyed => {
                ui = None;
            }
            _ => {}
        }
    });
}