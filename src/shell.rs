//! Window shell: a tao window hosting the UI in WebView2 via wry.
//!
//! The UI (`ui/`) is embedded in the exe and served from `http://app.localhost/`.
//! `ui/` talks to the Rust core through `window.api`, which is injected below and
//! forwards each call to [`eam::app::App`] over wry's IPC channel.

use crate::popup::{self, Popup};
use eam::app::App;
use eam::tray;
use eam::win_ffi;
use eam::winplat::WinPlatform;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
};
use serde_json::Value;
use std::borrow::Cow;
use std::num::NonZeroIsize;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows_sys::Win32::UI::WindowsAndMessaging::{EVENT_SYSTEM_FOREGROUND, WINEVENT_OUTOFCONTEXT};
use tao::platform::windows::{IconExtWindows, WindowExtWindows};
use tao::window::{Icon, Window, WindowBuilder};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use wry::http::{header::CONTENT_TYPE, Request, Response};
use wry::{NewWindowResponse, PageLoadEvent, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};

const TITLE: &str = "Epic Account Manager";
pub(crate) const HOST: &str = "app.localhost";
const ORIGIN: &str = "http://app.localhost";
const SINGLE_INSTANCE_MUTEX: &str = "Local\\EpicAccountManager.SingleInstance";

/// Everything the UI is made of; embedded in the exe and served from `http://app.localhost/`.
const ASSETS: &[(&str, &str, &str)] = &[
    ("/", "text/html; charset=utf-8", include_str!("../ui/index.html")),
    ("/index.html", "text/html; charset=utf-8", include_str!("../ui/index.html")),
    ("/styles.css", "text/css; charset=utf-8", include_str!("../ui/styles.css")),
    ("/profiles.js", "text/javascript; charset=utf-8", include_str!("../ui/profiles.js")),
    ("/locales/en.js", "text/javascript; charset=utf-8", include_str!("../ui/locales/en.js")),
    ("/locales/es.js", "text/javascript; charset=utf-8", include_str!("../ui/locales/es.js")),
    ("/locales/pl.js", "text/javascript; charset=utf-8", include_str!("../ui/locales/pl.js")),
    ("/strings.js", "text/javascript; charset=utf-8", include_str!("../ui/strings.js")),
    ("/updates.js", "text/javascript; charset=utf-8", include_str!("../ui/updates.js")),
    ("/renderer.js", "text/javascript; charset=utf-8", include_str!("../ui/renderer.js")),
    ("/segments.js", "text/javascript; charset=utf-8", include_str!("../ui/segments.js")),
    ("/motion.js", "text/javascript; charset=utf-8", include_str!("../ui/motion.js")),
    ("/tray.html", "text/html; charset=utf-8", include_str!("../ui/tray.html")),
    ("/tray.css", "text/css; charset=utf-8", include_str!("../ui/tray.css")),
    ("/tray.js", "text/javascript; charset=utf-8", include_str!("../ui/tray.js")),
];

/// Replaces the old Electron `preload.js`: same `window.api` surface, backed by wry IPC.
const BRIDGE_JS: &str = r#"
(() => {
  const pending = new Map();
  let next = 1;
  window.__eamReply = (id, reply) => {
    const resolve = pending.get(id);
    if (resolve) { pending.delete(id); resolve(reply); }
  };
  const call = (cmd, arg) => new Promise((resolve) => {
    const id = next++;
    pending.set(id, resolve);
    window.ipc.postMessage(JSON.stringify({ id, cmd, arg: arg === undefined ? {} : arg }));
  });
  window.api = Object.freeze({
    state: () => call('state'),
    checkUpdate: () => call('checkUpdate'),
    openRelease: (version) => call('openRelease', { version }),
    downloadUpdate: (version) => call('downloadUpdate', { version }),
    openUpdateFolder: (version) => call('openUpdateFolder', { version }),
    status: () => call('status'),
    save: (name, game) => call('save', { ...(name ? { name } : {}), ...(game ? { game } : {}) }),
    switchTo: (name, game) => call('switch', game ? { name, game } : { name }),
    rename: (oldName, newName) => call('rename', { oldName, newName }),
    remove: (name) => call('remove', { name }),
    settings: (patch) => call('settings', patch),
    browse: (opts) => call('browse', opts || {}),
    launch: () => call('launch'),
    pickImage: (opts) => call('pickImage', opts || {}),
    setAvatar: (name, avatar) => call('setAvatar', { name, avatar }),
    setMeta: (name, meta) => call('setMeta', { name, ...meta }),
    openDataFolder: () => call('openDataFolder'),
    games: () => call('games'),
    tray: (menu) => call('tray', menu),
    showWindow: () => call('showWindow'),
  });
})();
"#;

enum UserEvent {
    Reply { id: u64, json: String },
    Loaded,
    Show,
    Tray(tray::Menu),
    MenuClick(String),
    OpenTray(tray::Rect),
    Popup(popup::Message),
    ForegroundChanged,
}

static FOREGROUND_PROXY: OnceLock<EventLoopProxy<UserEvent>> = OnceLock::new();

/// Reports every change of the foreground window while it lives, so the tray popup can close the
/// moment another window takes over. It exists only while the popup is open: a system-wide hook
/// that is always on would wake the event loop for every window switch on the machine.
pub(crate) struct ForegroundWatch(HWINEVENTHOOK);

impl ForegroundWatch {
    /// `None` when Windows refuses the hook. That only costs the popup its fastest way of closing
    /// (it still closes on its own focus events), so it is never a reason to stop the app.
    pub(crate) fn start() -> Option<ForegroundWatch> {
        // SAFETY: the callback only reads a static and sends an event; it is called on this thread.
        let hook = unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                std::ptr::null_mut(),
                Some(foreground_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        };
        (!hook.is_null()).then_some(ForegroundWatch(hook))
    }
}

impl Drop for ForegroundWatch {
    fn drop(&mut self) {
        // SAFETY: the handle came from `SetWinEventHook` on this thread and is released once.
        unsafe { UnhookWinEvent(self.0) };
    }
}

/// Asks for one more look at the foreground window after `delay`. A focus change that happens while
/// the popup is still settling is ignored, and nothing else would report it afterwards.
pub(crate) fn recheck_foreground_in(delay: Duration) {
    if let Some(proxy) = FOREGROUND_PROXY.get().cloned() {
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            let _ = proxy.send_event(UserEvent::ForegroundChanged);
        });
    }
}

unsafe extern "system" fn foreground_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    _hwnd: windows_sys::Win32::Foundation::HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    if event == EVENT_SYSTEM_FOREGROUND {
        if let Some(proxy) = FOREGROUND_PROXY.get() {
            let _ = proxy.send_event(UserEvent::ForegroundChanged);
        }
    }
}

fn show(window: &Window) {
    window.set_visible(true);
    window.set_minimized(false);
    window.set_focus();
}

fn hide(window: &Window) {
    // A second instance shows the window through Win32, which tao does not notice. Setting it
    // visible first brings tao's state back in line; otherwise hiding would be skipped as a no-op.
    window.set_visible(true);
    window.set_visible(false);
}

fn tray_menu(model: &tray::Menu) -> tray_icon::menu::Result<Menu> {
    let menu = Menu::new();
    for (index, account) in model.accounts.iter().enumerate() {
        let item = CheckMenuItem::with_id(tray::account_id(index), &account.label, account.enabled, account.checked, None);
        menu.append(&item)?;
    }
    if !model.accounts.is_empty() {
        menu.append(&PredefinedMenuItem::separator())?;
    }
    if !model.games.is_empty() {
        menu.append(&MenuItem::new(&model.games_title, false, None))?;
        let none = !model.games.iter().any(|game| game.checked);
        menu.append(&CheckMenuItem::with_id(tray::NO_GAME_ID, &model.none, true, none, None))?;
        for (index, game) in model.games.iter().enumerate() {
            menu.append(&CheckMenuItem::with_id(tray::game_id(index), &game.label, true, game.checked, None))?;
        }
        menu.append(&PredefinedMenuItem::separator())?;
    }
    menu.append(&MenuItem::with_id(tray::OPEN_ID, &model.open, true, None))?;
    menu.append(&MenuItem::with_id(tray::QUIT_ID, &model.quit, true, None))?;
    Ok(menu)
}

/// `None` when Windows refuses the icon; the window then keeps closing the app as usual. Without a
/// native `menu` a right-click only reports itself, and the popup answers it.
fn create_tray(menu: Option<Menu>) -> Option<TrayIcon> {
    let builder = TrayIconBuilder::new()
        .with_icon(tray_icon::Icon::from_resource(1, None).ok()?)
        .with_tooltip(TITLE)
        .with_menu_on_left_click(false);
    let builder = match menu {
        Some(menu) => builder.with_menu(Box::new(menu)),
        None => builder,
    };
    builder.build().ok()
}

fn script(webview: &WebView, js: &str) {
    let _ = webview.evaluate_script(js);
}

/// Does what a tray entry stands for. `Quit` is the only one that ends the loop.
fn perform(
    action: tray::Action,
    app: &App,
    window: &Window,
    webview: &WebView,
    icon: &mut Option<TrayIcon>,
    control_flow: &mut ControlFlow,
) {
    // Everything but a switch is about something the person wants to see, so the window comes first.
    let go = |command: &str, name: &str| {
        show(window);
        script(webview, &format!("window.__eamTrayOpen({},{})", Value::String(command.into()), Value::String(name.into())));
    };
    match action {
        tray::Action::Open => show(window),
        tray::Action::Quit => {
            app.wait_idle();
            // The event loop ends the process without running destructors.
            icon.take();
            *control_flow = ControlFlow::Exit;
        }
        tray::Action::Switch(name) => script(webview, &format!("window.__eamTraySwitch({})", Value::String(name))),
        tray::Action::Game(id) => script(webview, &format!("window.__eamTraySetGame({})", Value::from(id))),
        tray::Action::Edit(name) => go("edit", &name),
        tray::Action::Add => go("add", ""),
        tray::Action::Settings => go("settings", ""),
    }
}

fn icon_area(rect: tray_icon::Rect) -> tray::Rect {
    let left = rect.position.x.round() as i32;
    let top = rect.position.y.round() as i32;
    tray::Rect { left, top, right: left + rect.size.width as i32, bottom: top + rect.size.height as i32 }
}

/// Lets native dialogs be modal to the main window while running on a worker thread.
struct Parent(isize);

impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let hwnd = NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?;
        let raw = RawWindowHandle::Win32(Win32WindowHandle::new(hwnd));
        // SAFETY: the HWND belongs to the main window, which lives until the process exits.
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

impl HasDisplayHandle for Parent {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::windows())
    }
}

pub(crate) fn app_webview<'a>(context: &'a mut WebContext, path: &str) -> WebViewBuilder<'a> {
    let page = format!("{ORIGIN}{path}");
    WebViewBuilder::new_with_web_context(context)
        // Override wry defaults so WebView2 retains its SmartScreen protection.
        .with_additional_browser_args("--disable-features=msWebOOUI,msPdfOOUI")
        .with_custom_protocol("app".into(), |_id, req| serve(req))
        .with_url(&page)
        .with_navigation_handler(move |url| url == page)
        .with_new_window_req_handler(|_url, _features| NewWindowResponse::Deny)
        .with_drag_drop_handler(|_event| true)
        .with_devtools(false)
        .with_browser_accelerator_keys(false)
        .with_default_context_menus(false)
        .with_theme(wry::Theme::Dark)
}

fn serve(req: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let path = req.uri().path();
    let Some(&(_, mime, body)) = ASSETS.iter().find(|(p, _, _)| *p == path) else {
        return Response::builder()
            .status(404)
            .header(CONTENT_TYPE, "text/plain")
            .body(Cow::Borrowed(&b"Not found"[..]))
            .expect("static response");
    };
    Response::builder()
        .status(200)
        .header(CONTENT_TYPE, mime)
        .body(Cow::Borrowed(body.as_bytes()))
        .expect("static response")
}

fn pick(parent: isize, title: &str, filter_name: &str, exts: &[&str]) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title(title)
        .add_filter(filter_name, exts)
        .set_parent(&Parent(parent))
        .pick_file()
}

/// Text for a native dialog. The UI sends it already translated, so cap the
/// length and drop control characters before handing it to Win32.
fn dialog_text(arg: &Value, key: &str, fallback: &str) -> String {
    arg.get(key)
        .and_then(Value::as_str)
        .map(|s| s.chars().filter(|c| !c.is_control()).take(80).collect::<String>())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn handle_ipc(req: Request<String>, app: &Arc<App>, proxy: &EventLoopProxy<UserEvent>, hwnd: isize) {
    // Only our own embedded page may drive the backend.
    if req.uri().host() != Some(HOST) {
        return;
    }
    let Ok(msg) = serde_json::from_str::<Value>(req.body()) else { return };
    let Some(id) = msg.get("id").and_then(Value::as_u64) else { return };
    let cmd = msg.get("cmd").and_then(Value::as_str).unwrap_or("").to_string();
    let arg = msg.get("arg").cloned().unwrap_or(Value::Null);

    // Window and tray commands belong to the UI thread, and have to be applied in the order sent.
    let window_event = match cmd.as_str() {
        "tray" => Some(UserEvent::Tray(tray::Menu::from_arg(&arg))),
        "showWindow" => Some(UserEvent::Show),
        _ => None,
    };
    if let Some(event) = window_event {
        let _ = proxy.send_event(event);
        let _ = proxy.send_event(UserEvent::Reply { id, json: r#"{"ok":true,"data":null}"#.to_string() });
        return;
    }

    let app = Arc::clone(app);
    let proxy = proxy.clone();
    // Commands can block for seconds (closing the launcher, native dialogs),
    // so they never run on the UI thread.
    std::thread::spawn(move || {
        let reply = match cmd.as_str() {
            "browse" => {
                let title = dialog_text(&arg, "title", "Select EpicGamesLauncher.exe");
                let filter = dialog_text(&arg, "filter", "EpicGamesLauncher.exe");
                app.apply_browse(pick(hwnd, &title, &filter, &["exe"]))
            }
            "pickImage" => {
                let title = dialog_text(&arg, "title", "Choose a picture");
                let filter = dialog_text(&arg, "filter", "Images");
                app.load_image(pick(hwnd, &title, &filter, &["png", "jpg", "jpeg", "webp", "gif", "bmp"]))
            }
            _ => app.call(&cmd, &arg),
        };
        let _ = proxy.send_event(UserEvent::Reply { id, json: reply.to_string() });
    });
}

pub fn run() {
    if let Err(message) = try_run() {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(TITLE)
            .set_description(message)
            .show();
    }
}

fn try_run() -> Result<(), String> {
    if !win_ffi::acquire_single_instance(SINGLE_INSTANCE_MUTEX) {
        win_ffi::focus_window_by_title(TITLE);
        return Ok(());
    }

    let platform = WinPlatform::new().map_err(|e| {
        format!("Cannot use the portable Data folder. Extract the application to a writable folder and try again.\n{e}")
    })?;
    let webview_dir = platform.webview_dir();
    let app = Arc::new(App::new(Arc::new(platform)));

    let mut builder = EventLoopBuilder::<UserEvent>::with_user_event();
    let event_loop = builder.build();
    let proxy = event_loop.create_proxy();
    let _ = FOREGROUND_PROXY.set(proxy.clone());

    let window = WindowBuilder::new()
        .with_title(TITLE)
        .with_inner_size(LogicalSize::new(1040.0, 720.0))
        .with_min_inner_size(LogicalSize::new(820.0, 560.0))
        .with_visible(false) // shown once the page has loaded, so there is no white flash
        .with_theme(Some(tao::window::Theme::Dark))
        .with_window_icon(Icon::from_resource(1, None).ok())
        .build(&event_loop)
        .map_err(|e| format!("Could not create the window: {e}"))?;
    let hwnd = window.hwnd();

    let mut context = WebContext::new(Some(webview_dir));

    let ipc_app = Arc::clone(&app);
    let ipc_proxy = proxy.clone();
    let load_proxy = proxy.clone();

    let webview = app_webview(&mut context, "/")
        .with_background_color((14, 14, 16, 255))
        .with_initialization_script(BRIDGE_JS)
        .with_ipc_handler(move |req| handle_ipc(req, &ipc_app, &ipc_proxy, hwnd))
        .with_on_page_load_handler(move |event, _url| {
            if matches!(event, PageLoadEvent::Finished) {
                let _ = load_proxy.send_event(UserEvent::Loaded);
            }
        })
        .build(&window)
        .map_err(|e| {
            format!(
                "Could not start the WebView2 runtime: {e}\n\n\
                 Epic Account Manager needs the Microsoft Edge WebView2 Runtime \
                 (preinstalled on Windows 11 and current Windows 10)."
            )
        })?;

    // Safety net: never leave the window hidden if the load event does not arrive.
    let fallback = proxy.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        let _ = fallback.send_event(UserEvent::Loaded);
    });

    // Without it the tray falls back to the native menu.
    let popup_proxy = proxy.clone();
    let mut popup = Popup::new(&event_loop, &mut context, move |msg| {
        let _ = popup_proxy.send_event(UserEvent::Popup(msg));
    })
    .ok();

    let menu_proxy = proxy.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let _ = menu_proxy.send_event(UserEvent::MenuClick(event.id.0));
    })));
    let icon_proxy = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |event| match event {
        TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } => {
            let _ = icon_proxy.send_event(UserEvent::Show);
        }
        TrayIconEvent::Click { button: MouseButton::Right, button_state: MouseButtonState::Up, rect, .. } => {
            let _ = icon_proxy.send_event(UserEvent::OpenTray(icon_area(rect)));
        }
        _ => {}
    }));

    let mut loaded = false;
    let mut icon: Option<TrayIcon> = None;
    let mut model: Option<tray::Menu> = None;
    let mut tooltip = TITLE.to_string();

    event_loop.run(move |event, _target, control_flow| {
        let _keep_alive = &context;
        *control_flow = ControlFlow::Wait;
        match event {

            Event::UserEvent(UserEvent::ForegroundChanged) => {
                if let Some(popup) = popup.as_mut() {
                    if popup.is_visible() {
                        popup.lost_focus();
                    }
                }
            }
            Event::UserEvent(UserEvent::Reply { id, json }) => {
                let _ = webview.evaluate_script(&format!("window.__eamReply({id},{json})"));
            }
            Event::UserEvent(UserEvent::Loaded) => {
                // Only once: the fallback timer must not reopen a window already closed to the tray.
                if !loaded {
                    loaded = true;
                    show(&window);
                }
            }
            Event::UserEvent(UserEvent::Show) => show(&window),
            Event::UserEvent(UserEvent::Tray(next)) => {
                let wanted = next.tooltip(TITLE);
                if let Some(popup) = &popup {
                    popup.render(&next);
                    if icon.is_none() {
                        icon = create_tray(None);
                    }
                    model = Some(next);
                } else if let Ok(menu) = tray_menu(&next) {
                    match &icon {
                        Some(icon) => icon.set_menu(Some(Box::new(menu))),
                        None => icon = create_tray(Some(menu)),
                    }
                    model = Some(next);
                }
                // The icon names the signed-in account, so a switch shows without opening anything.
                if let Some(icon) = &icon {
                    if tooltip != wanted && icon.set_tooltip(Some(&wanted)).is_ok() {
                        tooltip = wanted;
                    }
                }
            }
            Event::UserEvent(UserEvent::MenuClick(id)) => {
                if let Some(action) = model.as_ref().and_then(|model| model.action(&id)) {
                    perform(action, &app, &window, &webview, &mut icon, control_flow);
                }
                // Windows toggles the check mark on click; only a finished switch may move it.
                if let (Some(icon), Some(model)) = (&icon, &model) {
                    if let Ok(menu) = tray_menu(model) {
                        icon.set_menu(Some(Box::new(menu)));
                    }
                }
            }
            Event::UserEvent(UserEvent::OpenTray(area)) => {
                if let Some(popup) = popup.as_mut() {
                    popup.toggle(area);
                }
            }
            Event::UserEvent(UserEvent::Popup(msg)) => {
                if let Some(popup) = popup.as_mut() {
                    match msg {
                        popup::Message::Ready => {
                            if let Some(model) = &model {
                                popup.render(model);
                            }
                        }
                        popup::Message::Resize(height) => popup.resize(height),
                        popup::Message::Hide => popup.hide(),
                        popup::Message::Blur => popup.lost_focus(),
                        popup::Message::Action(id) => {
                            let action = model.as_ref().and_then(|model| model.action(&id));
                            // Picking a game is a setting, not a destination: the menu stays up and shows the choice.
                            if !matches!(action, Some(tray::Action::Game(_))) {
                                popup.hide();
                            }
                            if let Some(action) = action {
                                perform(action, &app, &window, &webview, &mut icon, control_flow);
                            }
                        }
                    }
                }
            }
            Event::WindowEvent { window_id, event, .. } => {
                if let Some(popup) = popup.as_mut().filter(|popup| popup.id() == window_id) {
                    match event {
                        WindowEvent::Focused(false) => popup.lost_focus(),
                        WindowEvent::CloseRequested => popup.hide(),
                        _ => {}
                    }
                } else if let WindowEvent::CloseRequested = event {
                    if icon.is_some() && app.close_to_tray() {
                        hide(&window);
                    } else {
                        app.wait_idle();
                        icon.take();
                        *control_flow = ControlFlow::Exit;
                    }
                }
            }
            _ => {}
        }
        if !matches!(*control_flow, ControlFlow::Exit) {
            *control_flow = ControlFlow::Wait;
        }
    })
}
