//! The tray menu: a second, frameless window hosting `ui/tray.html`. A right-click on the tray icon
//! brings it up next to the icon, and it closes when the focus goes elsewhere. A native menu cannot
//! be styled to match the app, which is why this is a page of its own.

use crate::shell::{recheck_foreground_in, serve, ForegroundWatch, HOST, ORIGIN};
use eam::tray::{self, Rect};
use eam::win_ffi;
use serde_json::Value;
use std::time::{Duration, Instant};
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event_loop::EventLoopWindowTarget;
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use tao::window::{Window, WindowBuilder, WindowId};
use wry::http::Request;
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};

/// `--w` in `ui/tray.css`. The window is the panel; the shadow and rounded corners come from Windows.
const WIDTH: f64 = 280.0;
const MIN_HEIGHT: f64 = 104.0;
const MAX_HEIGHT: f64 = 720.0;
/// A click on the tray icon takes the focus away, which closes the popup, and the same click would
/// then open it again. Within this time after closing, the icon does not reopen it.
const REOPEN_GUARD: Duration = Duration::from_millis(300);
/// Windows hands the focus to a freshly shown popup a moment later, and reports the window (and the page)
/// as unfocused until then. Focus loss within this time of showing does not close it.
const SETTLE: Duration = Duration::from_millis(400);

pub enum Message {
    Ready,
    Resize(f64),
    Hide,
    Blur,
    Action(String),
}

pub struct Popup {
    window: Window,
    webview: WebView,
    height: f64,
    anchor: Option<Rect>,
    hidden_at: Option<Instant>,
    shown_at: Option<Instant>,
    /// Alive while the popup is open.
    watch: Option<ForegroundWatch>,
}

fn message(req: Request<String>) -> Option<Message> {
    if req.uri().host() != Some(HOST) {
        return None;
    }
    let msg: Value = serde_json::from_str(req.body()).ok()?;
    match msg.get("cmd")?.as_str()? {
        "ready" => Some(Message::Ready),
        "hide" => Some(Message::Hide),
        "blur" => Some(Message::Blur),
        "resize" => Some(Message::Resize(msg.get("height")?.as_f64()?)),
        "action" => Some(Message::Action(msg.get("id")?.as_str()?.to_string())),
        _ => None,
    }
}

impl Popup {
    pub fn new<T: 'static>(
        target: &EventLoopWindowTarget<T>,
        context: &mut WebContext,
        notify: impl Fn(Message) + 'static,
    ) -> Result<Popup, String> {
        let window = WindowBuilder::new()
            // Its own title: a second instance looks the main window up by title.
            .with_title("Epic Account Manager tray")
            .with_inner_size(LogicalSize::new(WIDTH, MIN_HEIGHT))
            .with_decorations(false)
            .with_undecorated_shadow(true)
            .with_resizable(false)
            .with_always_on_top(true)
            .with_skip_taskbar(true)
            .with_visible(false)
            .with_focused(false)
            .build(target)
            .map_err(|e| e.to_string())?;

        win_ffi::round_corners(window.hwnd());

        let webview = WebViewBuilder::new_with_web_context(context)
            // The panel colour, so nothing white shows before the page has painted.
            .with_background_color((19, 19, 22, 255))
            .with_custom_protocol("app".into(), |_id, req| serve(req))
            .with_url(format!("{ORIGIN}/tray.html"))
            .with_ipc_handler(move |req| {
                if let Some(msg) = message(req) {
                    notify(msg);
                }
            })
            .with_navigation_handler(|url| url.starts_with(ORIGIN))
            .with_new_window_req_handler(|_url, _features| NewWindowResponse::Deny)
            .with_drag_drop_handler(|_event| true)
            .with_devtools(false)
            .with_browser_accelerator_keys(false)
            .with_default_context_menus(false)
            .with_theme(wry::Theme::Dark)
            .build(&window)
            .map_err(|e| e.to_string())?;

        Ok(Popup { window, webview, height: MIN_HEIGHT, anchor: None, hidden_at: None, shown_at: None, watch: None })
    }

    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    pub fn is_visible(&self) -> bool {
        self.window.is_visible()
    }

    pub fn render(&self, menu: &tray::Menu) {
        let _ = self.webview.evaluate_script(&format!("window.__eamTray({})", menu.json()));
    }

    /// The page sizes itself to its content, so the window follows it.
    pub fn resize(&mut self, height: f64) {
        self.height = height.clamp(MIN_HEIGHT, MAX_HEIGHT);
        self.window.set_inner_size(LogicalSize::new(WIDTH, self.height));
        if self.window.is_visible() {
            self.place();
        }
    }

    pub fn toggle(&mut self, anchor: Rect) {
        if self.window.is_visible() {
            self.hide();
            return;
        }
        if self.hidden_at.is_some_and(|at| at.elapsed() < REOPEN_GUARD) {
            return;
        }
        self.anchor = Some(anchor);
        self.place();
        self.shown_at = Some(Instant::now());
        self.watch = ForegroundWatch::start();
        recheck_foreground_in(SETTLE + Duration::from_millis(50));
        self.window.set_visible(true);
        self.window.set_focus();
        // Keys and the page's own blur event need the focus inside the page, not just on its window.
        let _ = self.webview.focus();
        let _ = self.webview.evaluate_script("window.__eamTrayShown()");
    }

    pub fn hide(&mut self) {
        self.watch = None;
        if self.window.is_visible() {
            self.window.set_visible(false);
            self.hidden_at = Some(Instant::now());
        }
    }

    /// While the page has the keyboard focus the window may report itself as unfocused, so only a
    /// focus that went to another window closes the popup here; the page's own blur covers the rest.
    pub fn lost_focus(&mut self) {
        if self.shown_at.is_some_and(|at| at.elapsed() < SETTLE) {
            return;
        }
        if win_ffi::foreground_window() != self.window.hwnd() {
            self.hide();
        }
    }

    fn place(&self) {
        let Some(anchor) = self.anchor else { return };
        let scale = self.window.scale_factor();
        let size = ((WIDTH * scale).round() as i32, (self.height * scale).round() as i32);
        let (x, y) = anchor.center();
        let work = win_ffi::work_area_near(x, y).unwrap_or(Rect {
            left: anchor.left - 4000,
            top: anchor.top - 4000,
            right: anchor.right + 4000,
            bottom: anchor.bottom + 4000,
        });
        let (x, y) = tray::popup_origin(anchor, size, work);
        self.window.set_outer_position(PhysicalPosition::new(x, y));
    }
}
