//! "Sign in with publik" in front of the app.
//!
//! The Hub window draws the screens (`ui/src/hub/SignIn.tsx`), the sign-in page
//! of publik runs in a child window. `run()` keeps everything else back until
//! the person is signed in: autostart, the pill, the Fn key, the WhatsApp sync
//! and the user's data are all touched in `start`, never before.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Emitter, Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::publik::{self, GateUi, Screen};
use crate::HUB_LABEL;

const SIGN_IN_LABEL: &str = "publik-sign-in";
const EVENT: &str = "whimpr://publik/gate";
/// Only the published app asks for the sign-in. Dev builds carry another identifier.
const RELEASE_IDENTIFIER: &str = "com.whimpr.whimprflow";

#[derive(Clone, Serialize)]
pub struct GateState {
    /// "checking", "sign_in", "signing_in", "unreachable" or "open".
    screen: &'static str,
    /// What publik answered, when it is more than "not reachable".
    message: Option<String>,
}

static STATE: Mutex<GateState> = Mutex::new(GateState { screen: "checking", message: None });
static PRESS: Mutex<Option<Sender<()>>> = Mutex::new(None);
/// The gate put the app into the Dock, so `open` has to take it out again.
static IN_DOCK: AtomicBool = AtomicBool::new(false);

fn set_state(app: &AppHandle, screen: &'static str, message: Option<String>) {
    let state = GateState { screen, message };
    *STATE.lock().unwrap() = state.clone();
    let _ = app.emit_to(HUB_LABEL, EVENT, state);
}

#[tauri::command]
pub fn publik_gate_state() -> GateState {
    STATE.lock().unwrap().clone()
}

/// The one button of the current screen: sign in, or retry.
#[tauri::command]
pub fn publik_gate_press() {
    if let Some(tx) = PRESS.lock().unwrap().as_ref() {
        let _ = tx.send(());
    }
}

/// `PUBLIK_SELF_TEST=1`: print the self-test line and exit. Call it before
/// anything else in `setup`, so no window, login item or user data is touched.
pub fn self_test(app: &AppHandle) {
    if std::env::var_os("PUBLIK_SELF_TEST").is_some() {
        publik::ensure_signed_in(&mut HubGate { app: app.clone(), offline_tries: 0 });
    }
}

/// Runs `start` on the main thread once the person is signed in (at once in dev builds).
pub fn run<F>(app: &AppHandle, start: F) -> tauri::Result<()>
where
    F: FnOnce(&AppHandle) -> tauri::Result<()> + Send + 'static,
{
    if cfg!(debug_assertions) || app.config().identifier != RELEASE_IDENTIFIER {
        start(app)?;
        set_state(app, "open", None);
        return Ok(());
    }
    let app = app.clone();
    std::thread::spawn(move || {
        publik::ensure_signed_in(&mut HubGate { app: app.clone(), offline_tries: 0 });
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Err(e) = start(&handle) {
                eprintln!("[whimpr] start after sign-in failed: {e}");
                handle.exit(1);
                return;
            }
            set_state(&handle, "open", None);
            if IN_DOCK.swap(false, Ordering::SeqCst) {
                #[cfg(target_os = "macos")]
                let _ = handle.set_activation_policy(tauri::ActivationPolicy::Accessory);
                if let Some(w) = handle.get_webview_window(HUB_LABEL) {
                    let _ = w.set_focus();
                }
            }
        });
    });
    Ok(())
}

struct HubGate {
    app: AppHandle,
    offline_tries: u32,
}

impl GateUi for HubGate {
    fn show(&mut self, s: &Screen, done: Arc<AtomicBool>) -> Option<&'static str> {
        let (tx, rx) = mpsc::channel();
        *PRESS.lock().unwrap() = Some(tx);
        // In the Dock while the gate is up: a person who fetches a code from the
        // mail app has no menu-bar icon yet to find this window again.
        if !IN_DOCK.swap(true, Ordering::SeqCst) {
            #[cfg(target_os = "macos")]
            let _ = self.app.set_activation_policy(tauri::ActivationPolicy::Regular);
        }
        let offline = s.id == "unreachable";
        let message = (offline && s.body != publik::UNREACHABLE).then(|| s.body.clone());
        set_state(&self.app, s.id, message);

        // Started at login before the network is up: try again without a click,
        // after 5, 10, 20, 40 and then every 60 seconds.
        let retry_at = offline.then(|| {
            let wait = (5u64 << self.offline_tries.min(4)).min(60);
            self.offline_tries += 1;
            Instant::now() + Duration::from_secs(wait)
        });
        let pressed = loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(()) => break s.buttons.first().map(|(id, _)| *id),
                Err(RecvTimeoutError::Disconnected) => break None,
                Err(RecvTimeoutError::Timeout) => {
                    if done.load(Ordering::SeqCst) {
                        break None;
                    }
                    if retry_at.is_some_and(|t| Instant::now() >= t) {
                        break Some("retry");
                    }
                }
            }
        };
        *PRESS.lock().unwrap() = None;
        if !offline {
            self.offline_tries = 0;
        }
        set_state(&self.app, "checking", None);
        pressed
    }

    /// Never called: `sign_in` below is always there, so no browser opens.
    fn open_url(&mut self, _url: &str) {}

    fn sign_in(&mut self) -> Option<Box<dyn FnOnce(&str) -> &'static str + '_>> {
        let app = self.app.clone();
        Some(Box::new(move |embed_url: &str| {
            set_state(&app, "signing_in", None);
            let end = sign_in_window(&app, embed_url);
            set_state(&app, "checking", None);
            end
        }))
    }
}

/// The sign-in page of publik in a child window of the Hub. Blocks until it
/// ends, so never call it from the main thread. "done" once /embed/done has
/// loaded, "closed" when the person closes the window.
///
/// The page is remote: Tauri refuses it every command of the app, because no
/// capability names this window or a remote origin. Keep it that way.
fn sign_in_window(app: &AppHandle, embed_url: &str) -> &'static str {
    if let Some(old) = app.get_webview_window(SIGN_IN_LABEL) {
        let _ = old.destroy();
    }
    // The window has no address bar, so it only ever starts on publik's own page.
    if !embed_url.starts_with(&format!("{}/", publik::origin())) {
        eprintln!("[whimpr] publik sent a sign-in address outside its own site");
        return "closed";
    }
    let (Some(hub), Ok(url)) = (app.get_webview_window(HUB_LABEL), embed_url.parse::<Url>()) else {
        return "closed";
    };
    let (tx, rx) = mpsc::channel();
    let done = tx.clone();
    let window = WebviewWindowBuilder::new(app, SIGN_IN_LABEL, WebviewUrl::External(url))
        .title("publik")
        .inner_size(480.0, 720.0)
        .incognito(true) // keeps no cookies
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_navigation(|url| matches!(url.scheme(), "https" | "about" | "blob" | "data"))
        .on_page_load(move |window, page| {
            if matches!(page.event(), PageLoadEvent::Finished)
                && page.url().path().starts_with("/embed/done")
            {
                let _ = done.send("done");
                let _ = window.close();
            }
        })
        .parent(&hub)
        .and_then(|builder| builder.build());
    let window = match window {
        Ok(w) => w,
        Err(e) => {
            eprintln!("[whimpr] publik sign-in window: {e}");
            return "closed";
        }
    };
    window.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            let _ = tx.send("closed");
        }
    });
    rx.recv().unwrap_or("closed")
}
