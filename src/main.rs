use serde::Deserialize;
use std::collections::HashMap;
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use wry::{Rect, WebView, WebViewBuilder};

const CHROME_HEIGHT: u32 = 82; // tab bar (38) + navbar (44)
const SIDEBAR_WIDTH: u32 = 380;
const CHROME_HTML: &str = include_str!("../ui/chrome.html");
const SIDEBAR_HTML: &str = include_str!("../ui/sidebar.html");

#[derive(Debug, Clone)]
enum AppEvent {
    NewTab { tab_id: u32, url: String },
    CloseTab { tab_id: u32 },
    SwitchTab { tab_id: u32 },
    Navigate { tab_id: u32, url: String },
    GoBack { tab_id: u32 },
    GoForward { tab_id: u32 },
    Reload { tab_id: u32 },
    ToggleSidebar,
    Resize,
}

#[derive(Deserialize)]
struct IpcMessage {
    cmd: String,
    #[serde(rename = "tabId")]
    tab_id: Option<u32>,
    url: Option<String>,
}

struct BrowserState {
    tabs: HashMap<u32, WebView>,
    active_tab: u32,
    sidebar_visible: bool,
    window_width: u32,
    window_height: u32,
}

impl BrowserState {
    fn content_width(&self) -> u32 {
        if self.sidebar_visible {
            self.window_width.saturating_sub(SIDEBAR_WIDTH)
        } else {
            self.window_width
        }
    }

    fn content_rect(&self) -> Rect {
        Rect {
            position: LogicalPosition::new(0, CHROME_HEIGHT).into(),
            size: LogicalSize::new(
                self.content_width(),
                self.window_height.saturating_sub(CHROME_HEIGHT),
            )
            .into(),
        }
    }

    fn sidebar_rect(&self) -> Rect {
        Rect {
            position: LogicalPosition::new(self.content_width(), CHROME_HEIGHT).into(),
            size: LogicalSize::new(
                SIDEBAR_WIDTH,
                self.window_height.saturating_sub(CHROME_HEIGHT),
            )
            .into(),
        }
    }

    fn chrome_rect(&self) -> Rect {
        Rect {
            position: LogicalPosition::new(0, 0).into(),
            size: LogicalSize::new(self.window_width, CHROME_HEIGHT).into(),
        }
    }

    fn relayout_active(&self) {
        if let Some(wv) = self.tabs.get(&self.active_tab) {
            let _ = wv.set_bounds(self.content_rect());
            let _ = wv.set_visible(true);
        }
    }
}

fn create_tab_webview(
    window: &tao::window::Window,
    state: &BrowserState,
    url: &str,
) -> wry::Result<WebView> {
    let webview = WebViewBuilder::new()
        .with_bounds(state.content_rect())
        .with_url(url)
        .build(window)?;
    Ok(webview)
}

fn main() {
    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("OpenClaw Browser")
        .with_inner_size(LogicalSize::new(1400u32, 900u32))
        .with_min_inner_size(LogicalSize::new(800u32, 600u32))
        .build(&event_loop)
        .unwrap();

    let win_size = window.inner_size();

    let mut state = BrowserState {
        tabs: HashMap::new(),
        active_tab: 1,
        sidebar_visible: true,
        window_width: win_size.width,
        window_height: win_size.height,
    };

    // Chrome bar (tabs + navigation)
    let chrome_proxy = proxy.clone();
    let chrome_webview = WebViewBuilder::new()
        .with_bounds(state.chrome_rect())
        .with_html(CHROME_HTML)
        .with_ipc_handler(move |msg| {
            if let Ok(ipc) = serde_json::from_str::<IpcMessage>(&msg.body()) {
                let event = match ipc.cmd.as_str() {
                    "new_tab" => Some(AppEvent::NewTab {
                        tab_id: ipc.tab_id.unwrap_or(0),
                        url: ipc.url.unwrap_or_else(|| "https://google.com".into()),
                    }),
                    "close_tab" => ipc.tab_id.map(|id| AppEvent::CloseTab { tab_id: id }),
                    "switch_tab" => ipc.tab_id.map(|id| AppEvent::SwitchTab { tab_id: id }),
                    "navigate" => ipc.tab_id.map(|id| AppEvent::Navigate {
                        tab_id: id,
                        url: ipc.url.unwrap_or_default(),
                    }),
                    "go_back" => ipc.tab_id.map(|id| AppEvent::GoBack { tab_id: id }),
                    "go_forward" => ipc.tab_id.map(|id| AppEvent::GoForward { tab_id: id }),
                    "reload" => ipc.tab_id.map(|id| AppEvent::Reload { tab_id: id }),
                    "toggle_sidebar" => Some(AppEvent::ToggleSidebar),
                    _ => None,
                };
                if let Some(e) = event {
                    let _ = chrome_proxy.send_event(e);
                }
            }
        })
        .build(&window)
        .expect("Failed to create chrome webview");

    // Sidebar (OpenClaw chat)
    let sidebar_webview = WebViewBuilder::new()
        .with_bounds(state.sidebar_rect())
        .with_html(SIDEBAR_HTML)
        .build(&window)
        .expect("Failed to create sidebar webview");

    // First tab
    let first_tab = create_tab_webview(&window, &state, "https://google.com")
        .expect("Failed to create first tab");
    state.tabs.insert(1, first_tab);

    // Event loop
    let resize_proxy = proxy.clone();

    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,

            Event::WindowEvent {
                event: WindowEvent::Resized(size),
                ..
            } => {
                state.window_width = size.width;
                state.window_height = size.height;
                let _ = resize_proxy.send_event(AppEvent::Resize);
            }

            Event::UserEvent(app_event) => match app_event {
                AppEvent::NewTab { tab_id, url } => {
                    // Hide current tab
                    if let Some(wv) = state.tabs.get(&state.active_tab) {
                        let _ = wv.set_visible(false);
                    }
                    // Create new tab
                    if let Ok(wv) = create_tab_webview(&window, &state, &url) {
                        state.tabs.insert(tab_id, wv);
                        state.active_tab = tab_id;
                    }
                }

                AppEvent::CloseTab { tab_id } => {
                    state.tabs.remove(&tab_id);
                }

                AppEvent::SwitchTab { tab_id } => {
                    if state.tabs.contains_key(&tab_id) {
                        // Hide old
                        if let Some(wv) = state.tabs.get(&state.active_tab) {
                            let _ = wv.set_visible(false);
                        }
                        state.active_tab = tab_id;
                        state.relayout_active();
                    }
                }

                AppEvent::Navigate { tab_id, url } => {
                    if let Some(wv) = state.tabs.get(&tab_id) {
                        let _ = wv.load_url(&url);
                    }
                }

                AppEvent::GoBack { tab_id } => {
                    if let Some(wv) = state.tabs.get(&tab_id) {
                        let _ = wv.evaluate_script("window.history.back()");
                    }
                }

                AppEvent::GoForward { tab_id } => {
                    if let Some(wv) = state.tabs.get(&tab_id) {
                        let _ = wv.evaluate_script("window.history.forward()");
                    }
                }

                AppEvent::Reload { tab_id } => {
                    if let Some(wv) = state.tabs.get(&tab_id) {
                        let _ = wv.evaluate_script("window.location.reload()");
                    }
                }

                AppEvent::ToggleSidebar => {
                    state.sidebar_visible = !state.sidebar_visible;
                    let _ = sidebar_webview.set_visible(state.sidebar_visible);
                    // Relayout
                    let _ = chrome_webview.set_bounds(state.chrome_rect());
                    state.relayout_active();
                    if state.sidebar_visible {
                        let _ = sidebar_webview.set_bounds(state.sidebar_rect());
                    }
                }

                AppEvent::Resize => {
                    let _ = chrome_webview.set_bounds(state.chrome_rect());
                    state.relayout_active();
                    if state.sidebar_visible {
                        let _ = sidebar_webview.set_bounds(state.sidebar_rect());
                    }
                }
            },

            _ => {}
        }
    });
}
