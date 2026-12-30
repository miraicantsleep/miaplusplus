//! ITS sign-in and connection state.
mod apps;
#[cfg(any(target_os = "android", test))]
pub(crate) mod background;
mod logout;
mod snapshot;
mod storage;
#[cfg(target_os = "android")]
pub(crate) use storage::open_android_store;

use self::apps::{App, AppStatus, Connection, ConnectionState};
use self::apps::{classroom, material_io, mia, student_connect};
use self::snapshot::Account;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    marker::PhantomData,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::{Emitter, Manager};
use tokio_util::sync::CancellationToken;
use zeroize::Zeroize;

const PORTAL_AUTH: &str = "https://portal.its.ac.id/api/auth";
const NO_WINDOW: &str = "Could not open the sign-in window. Please try again.";
const UNVERIFIED: &str = "Could not verify your myITS session. Please try again.";
const UNREACHABLE: &str = "Could not reach ITS. Check your connection and retry.";
/// How long a check of the saved sign-in may take before the app opens on
/// the data it saved last. ITS usually answers well before that.
const PATIENCE: Duration = Duration::from_secs(3);
// Each poll reads only local window state, never the network.
const POLL: Duration = Duration::from_millis(250);
pub(super) type AuthResult<T> = Result<T, String>;

/// Typestate for one generation of auth work. Every `begin` starts a new
/// generation, so a ticket from an older one stops matching; the marker says
/// what the ticket proves, so an operation in flight and a live sign-in can't
/// be passed for each other.
struct Ticket<S> {
    generation: u64,
    proof: PhantomData<fn() -> S>,
}
/// Checking, signing in or signing out, started by `Inner::begin`.
enum Busy {}
/// A finished sign-in whose ITS apps may connect, from `Inner::live`.
enum Live {}
impl<S> Ticket<S> {
    fn new(generation: u64) -> Self {
        Self {
            generation,
            proof: PhantomData,
        }
    }
    /// The label of this generation's sign-in window.
    fn window(self) -> String {
        label(self.generation)
    }
}
impl<S> Clone for Ticket<S> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<S> Copy for Ticket<S> {}

#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    #[default]
    Checking,
    SigningIn,
    SigningOut,
    SignedIn,
    SignedOut,
    Error,
}
impl Phase {
    fn busy(self) -> bool {
        matches!(self, Self::Checking | Self::SigningIn | Self::SigningOut)
    }
}
#[derive(Clone, Default, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub state: Phase,
    pub revision: u64,
    pub name: Option<String>,
    /// While checking and after an error: whose saved data the app can show,
    /// as ITS has not answered. Nothing is asked of ITS for them until then.
    pub username: Option<String>,
    /// "S1", "S2", "S3", "D3" or "D4", from MIA; absent when MIA did not say.
    pub degree: Option<String>,
    pub message: Option<String>,
    /// The sign-in ran out; the student did not end it. What the app keeps
    /// for them, such as planned reminders, then stays.
    pub expired: bool,
    /// A saved sign-in is there, and ITS could not be asked about it.
    pub unchecked: bool,
    pub apps: Vec<AppStatus>,
}
impl Status {
    fn new(state: Phase) -> Self {
        Self {
            state,
            ..Self::default()
        }
    }
    fn error(message: String) -> Self {
        Self {
            message: Some(message),
            ..Self::new(Phase::Error)
        }
    }
    /// Whose data the app may show: the signed-in student's, or the account
    /// the saved data belongs to while ITS cannot be asked.
    fn shown(&self) -> Option<&str> {
        matches!(self.state, Phase::SignedIn | Phase::Checking | Phase::Error)
            .then_some(self.username.as_deref())?
    }
    /// ITS no longer takes the saved sign-in.
    fn expired() -> Self {
        Self {
            message: Some(apps::LOGIN_REQUIRED.into()),
            expired: true,
            ..Self::new(Phase::SignedOut)
        }
    }
}
#[derive(Default)]
struct Inner {
    status: Option<Status>,
    generation: u64,
    revision: u64,
    clients: HashMap<App, Arc<Connection>>,
    session: Option<Arc<Session>>,
    cancel: CancellationToken,
}
impl Inner {
    fn clear_clients(&mut self) {
        self.clients.clear();
    }
    fn cancel_work(&mut self) {
        self.cancel.cancel();
        self.cancel = CancellationToken::new();
        self.generation += 1;
        self.clear_clients();
    }
    fn phase(&self) -> Option<Phase> {
        self.status.as_ref().map(|status| status.state)
    }
    fn busy(&self) -> bool {
        self.phase().is_some_and(Phase::busy)
    }
    fn current(&self, ticket: Ticket<Busy>) -> bool {
        self.generation == ticket.generation && self.busy()
    }
    fn update(&mut self, mut status: Status) -> Status {
        self.revision += 1;
        status.revision = self.revision;
        self.status = Some(status.clone());
        status
    }
    fn begin(&mut self, phase: Phase) -> Option<(Ticket<Busy>, Status)> {
        if self.busy() {
            return None;
        }
        self.cancel_work();
        let status = self.update(Status::new(phase));
        Some((Ticket::new(self.generation), status))
    }
    fn finish(&mut self, ticket: Ticket<Busy>, status: Status) -> Option<Status> {
        if !self.current(ticket) {
            return None;
        }
        Some(self.update(status))
    }
    /// Names whose saved data the app can show until ITS has answered.
    fn offline(&mut self, ticket: Ticket<Busy>, account: Account) -> Option<Status> {
        if !self.current(ticket) {
            return None;
        }
        Some(self.update(Status {
            name: account.name,
            username: Some(account.username),
            degree: account.degree,
            apps: apps::all(ConnectionState::Checking),
            ..Status::new(Phase::Checking)
        }))
    }
    /// How a sign-in, or a check of the saved one, ends without an answer: a
    /// saved sign-in then still waits for one.
    fn unanswered(&self, status: Status) -> Status {
        Status {
            unchecked: self.session.is_some(),
            ..status
        }
    }
    /// The same for one that failed. Saved data that is shown stays.
    fn failed(&self, error: String) -> Status {
        let status = self.unanswered(Status::error(error));
        match self.status.clone() {
            Some(last) if status.unchecked && last.shown().is_some() => Status {
                name: last.name,
                username: last.username,
                degree: last.degree,
                apps: apps::all(ConnectionState::Failed),
                ..status
            },
            _ => status,
        }
    }
    /// Starts another check of the saved sign-in. Saved data that is shown
    /// stays, with what went wrong last, until ITS has answered.
    fn check_again(&mut self) -> Option<(Ticket<Busy>, Status)> {
        let last = self.status.clone()?;
        let (id, status) = self.begin(Phase::Checking)?;
        if last.shown().is_none() {
            return Some((id, status));
        }
        let status = self.update(Status {
            state: Phase::Checking,
            unchecked: false,
            ..last
        });
        Some((id, status))
    }
    /// The live sign-in, when there is one.
    fn live(&self) -> Option<Ticket<Live>> {
        (self.phase() == Some(Phase::SignedIn)).then(|| Ticket::new(self.generation))
    }
    fn connecting(&self, ticket: Ticket<Live>) -> bool {
        self.live()
            .is_some_and(|live| live.generation == ticket.generation)
    }
    /// Ends a live sign-in that ITS no longer takes, with everything that
    /// still ran on it, so the student can sign in again.
    fn expire(&mut self, ticket: Ticket<Live>) -> Option<Status> {
        if !self.connecting(ticket) {
            return None;
        }
        self.cancel_work();
        self.session = None;
        Some(self.update(Status::expired()))
    }
    /// Whether what a request on this connection brought still counts. An
    /// answer does not once the service was connected again, since it may be
    /// out of date. A file that is already saved does, for the same sign-in.
    fn accepts(
        &self,
        ticket: Ticket<Live>,
        target: App,
        connection: &Arc<Connection>,
        saved: bool,
    ) -> bool {
        let current = self.clients.get(&target);
        self.connecting(ticket)
            && (saved || current.is_some_and(|current| Arc::ptr_eq(current, connection)))
    }
    fn remember(&mut self, ticket: Ticket<Busy>, session: &Session) -> bool {
        if !self.current(ticket) {
            return false;
        }
        self.session = Some(Arc::new(session.clone()));
        true
    }
}
#[derive(Default)]
pub struct AuthState(Mutex<Inner>);
fn auth(app: &tauri::AppHandle) -> std::sync::MutexGuard<'_, Inner> {
    app.state::<AuthState>().inner().lock()
}
impl AuthState {
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(|poisoned| {
            let mut inner = poisoned.into_inner();
            inner.cancel_work();
            inner.session = None;
            inner.update(Status::error(
                "Authentication was interrupted. Please sign in again.".into(),
            ));
            self.0.clear_poison();
            inner
        })
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Session {
    pub version: u8,
    pub cookies: Vec<(String, String)>,
}
impl Drop for Session {
    fn drop(&mut self) {
        for (_, cookie) in &mut self.cookies {
            cookie.zeroize();
        }
    }
}
impl Session {
    /// Keeps only the host-only central SSO cookie. Without one that is still
    /// valid the answer is `LOGIN_REQUIRED`.
    pub(super) fn central_only(&self) -> AuthResult<Self> {
        if self.version != 1 || self.cookies.len() > 128 {
            return Err("Unsupported saved session. Please sign in again.".into());
        }
        let cookies = self
            .cookies
            .iter()
            .find_map(|(origin, raw)| {
                let url = tauri::Url::parse(origin).ok()?;
                if raw.len() > 8192
                    || !url.username().is_empty()
                    || url.password().is_some()
                    || url.fragment().is_some()
                    || url.query().is_some()
                    || url.path() != "/"
                    || url.scheme() != "https"
                    || url.host_str() != Some("my.its.ac.id")
                    || url.port_or_known_default() != Some(443)
                {
                    return None;
                }
                let mut cookie = tauri::webview::Cookie::parse(raw.to_owned()).ok()?;
                if cookie.name() != "session"
                    || cookie.value().is_empty()
                    || cookie.value().bytes().any(|byte| byte <= 32 || byte >= 127)
                    || cookie
                        .domain()
                        .is_some_and(|domain| domain.trim_start_matches('.') != "my.its.ac.id")
                    || cookie.path().is_some_and(|path| path != "/")
                    || cookie.max_age().is_some_and(|age| age.whole_seconds() <= 0)
                    || cookie.expires_datetime().is_some_and(|expiry| {
                        expiry.unix_timestamp()
                            <= std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_secs() as i64
                    })
                {
                    return None;
                }
                cookie.unset_domain();
                cookie.set_path("/");
                cookie.set_secure(true);
                cookie.set_http_only(true);
                Some(("https://my.its.ac.id/".into(), cookie.to_string()))
            })
            .ok_or(apps::LOGIN_REQUIRED)?;
        Ok(Self {
            version: 1,
            cookies: vec![cookies],
        })
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Restore,
    Interactive,
}
fn label(generation: u64) -> String {
    format!("its-auth-{generation}")
}
fn on_portal(url: &tauri::Url) -> bool {
    url.scheme() == "https"
        && url.host_str() == Some("portal.its.ac.id")
        && url.port_or_known_default() == Some(443)
}
pub(super) fn allowed(url: &tauri::Url) -> bool {
    url.scheme() == "https"
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
        && matches!(
            url.host_str(),
            Some(
                "portal.its.ac.id"
                    | "my.its.ac.id"
                    | "login.microsoftonline.com"
                    | "login.live.com"
                    | "account.live.com"
            )
        )
}
pub(crate) fn local_origin(url: &tauri::Url) -> bool {
    if !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    (url.scheme() == "tauri" && url.host_str() == Some("localhost") && url.port().is_none())
        || (matches!(url.scheme(), "http" | "https")
            && url.host_str() == Some("tauri.localhost")
            && url.port().is_none())
        || (cfg!(debug_assertions)
            && url.scheme() == "http"
            && url.port() == Some(1420)
            && dev_host(url))
}
/// Debug builds load the Vite server from this machine, or over the LAN
/// from a phone, where `tauri android dev` serves it on a private address.
fn dev_host(url: &tauri::Url) -> bool {
    match url.host_str() {
        Some("localhost") => true,
        Some(host) => host
            .parse::<std::net::Ipv4Addr>()
            .is_ok_and(|ip| ip.is_loopback() || ip.is_private()),
        None => false,
    }
}
/// Closing a window on Android drops its WebView but leaves its Activity
/// open, so the sign-in Activity is finished from Kotlin (SignInPlugin.kt).
#[cfg(target_os = "android")]
pub struct SignInActivity(tauri::plugin::PluginHandle<tauri::Wry>);
#[cfg(target_os = "android")]
pub fn android_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("sign-in")
        .setup(|app, api| {
            let handle = api.register_android_plugin("com.mirai.miaplusplus", "SignInPlugin")?;
            app.manage(SignInActivity(handle));
            Ok(())
        })
        .build()
}
pub(crate) fn authorize(window: &tauri::WebviewWindow) -> AuthResult<()> {
    let url = window.url().map_err(|_| "Untrusted caller")?;
    if window.label() != "main" || !local_origin(&url) {
        return Err("Untrusted caller".into());
    }
    if !cfg!(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "linux",
        target_os = "android"
    )) {
        return Err("Sign-in is currently supported on Windows, macOS, Linux and Android.".into());
    }
    Ok(())
}
fn publish(app: &tauri::AppHandle, status: Status) {
    let _ = app.emit_to("main", "auth:changed", status);
}
fn active(app: &tauri::AppHandle, id: Ticket<Busy>) -> bool {
    auth(app).current(id)
}
fn identity(body: &serde_json::Value) -> AuthResult<Status> {
    let username = body
        .get("preferred_username")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .ok_or("ITS did not confirm the signed-in account. Please retry.")?;
    Ok(Status {
        name: body.get("name").and_then(|v| v.as_str()).map(str::to_owned),
        username: Some(username.into()),
        ..Status::new(Phase::SignedIn)
    })
}
fn decode_reply(body: &serde_json::Value) -> AuthResult<Option<Status>> {
    let Some(http) = body.get("http").and_then(|v| v.as_u64()) else {
        return Ok(None);
    };
    match http {
        200 => identity(body).map(Some),
        302 | 401 | 403 => Ok(Some(Status::new(Phase::SignedOut))),
        0 => Err(UNREACHABLE.into()),
        _ => Err(format!(
            "ITS answered with an error ({http}) while checking your session. Please try again."
        )),
    }
}
// Return account identity, never cookies, through the webview.
fn verify(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    id: Ticket<Busy>,
    deadline: Instant,
) -> AuthResult<Status> {
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce).map_err(|_| UNVERIFIED)?;
    let key = serde_json::to_string(&format!("__mia_verify_{nonce:x?}")).unwrap();
    window.eval(format!(r#"(() => {{
        if(location.origin!=='https://portal.its.ac.id')return;
        const key={key}, probe={{controller:new AbortController(),result:null}};
        window[key]=probe;
        const timer=setTimeout(()=>probe.controller.abort(),15000);
        fetch('/api/api/sso/get/user-info',{{credentials:'include',redirect:'manual',referrer:'https://portal.its.ac.id/',referrerPolicy:'origin',headers:{{Accept:'application/json'}},signal:probe.controller.signal}})
        .then(async r=>{{const b=r.ok?await r.json():{{}};probe.result={{http:r.type==='opaqueredirect'?302:r.status,name:b.name,preferred_username:b.preferred_username}};}})
        .catch(()=>{{probe.result={{http:0}};}}).finally(()=>clearTimeout(timer));
    }})()"#)).map_err(|_| UNVERIFIED)?;
    let result = (|| {
        while active(app, id) && Instant::now() < deadline {
            if !window.url().is_ok_and(|u| on_portal(&u)) {
                return Ok(Status::new(Phase::SignedOut));
            }
            let (tx, rx) = std::sync::mpsc::channel();
            window
                .eval_with_callback(format!("window[{key}]?.result ?? null"), move |v| {
                    let _ = tx.send(v);
                })
                .map_err(|_| UNVERIFIED)?;
            let remaining = deadline
                .saturating_duration_since(Instant::now())
                .min(Duration::from_secs(2));
            if let Ok(raw) = rx.recv_timeout(remaining)
                && let Ok(body) = serde_json::from_str(&raw)
                && let Some(status) = decode_reply(&body)?
            {
                return Ok(status);
            }
            std::thread::sleep(POLL);
        }
        Err("ITS verification was cancelled or timed out. Please retry.".into())
    })();
    let _ = window.eval(format!(
        "window[{key}]?.controller.abort();delete window[{key}]"
    ));
    result
}
/// The portal page reported who signed in, but a script on that page could
/// say anything. Ask the portal again from here with the captured cookie,
/// keep its answer, and refuse a session that belongs to someone else.
fn confirm_identity(
    app: &tauri::AppHandle,
    reported: &Status,
    session: Session,
) -> AuthResult<(Status, Option<Session>)> {
    let cancel = auth(app).cancel.clone();
    let body = tauri::async_runtime::block_on(apps::portal_identity(&session, cancel))?;
    let confirmed = identity(&body)?;
    if !same_account(reported, &confirmed) {
        return Err("ITS did not confirm the signed-in account. Please retry.".into());
    }
    Ok((confirmed, Some(session)))
}
fn same_account(reported: &Status, confirmed: &Status) -> bool {
    reported
        .username
        .as_deref()
        .zip(confirmed.username.as_deref())
        .is_some_and(|(left, right)| left.eq_ignore_ascii_case(right))
}
fn capture(window: &tauri::WebviewWindow) -> AuthResult<Session> {
    let cookies = window
        .cookies_for_url("https://my.its.ac.id/".parse().unwrap())
        .map_err(|_| UNVERIFIED)?;
    session_from(cookies, cfg!(target_os = "android"))
}
/// Android's WebView reports only `name=value` for the cookies sent to a
/// URL, so with `hostless` a cookie without a domain counts as my.its.ac.id's.
fn session_from(
    cookies: Vec<tauri::webview::Cookie<'static>>,
    hostless: bool,
) -> AuthResult<Session> {
    let cookies = cookies
        .into_iter()
        .filter_map(|mut c| {
            let domain = match c.domain() {
                Some(domain) => domain.to_owned(),
                None if hostless => "my.its.ac.id".to_owned(),
                None => return None,
            };
            let host = domain.trim_start_matches('.');
            if host != "my.its.ac.id" || c.name() != "session" {
                return None;
            }
            let origin = format!("https://{host}/");
            if !domain.starts_with('.') {
                c.unset_domain();
            }
            Some((origin, c.to_string()))
        })
        .collect();
    Session {
        version: 1,
        cookies,
    }
    .central_only()
}
/// The wait after `failures` portal checks that did not find a signed-in
/// account. The portal often needs a moment after the redirect before it
/// reports the account, so the first retries come quickly.
fn probe_delay(failures: u32) -> Duration {
    Duration::from_millis(250u64.saturating_mul(1 << failures.min(7)).min(30_000))
}
fn run(app: &tauri::AppHandle, id: Ticket<Busy>) -> AuthResult<()> {
    let saved = auth(app).session.clone();
    if !active(app, id) {
        return Err("Sign-in was cancelled.".into());
    }
    #[cfg(target_os = "windows")]
    let profile = tempfile::Builder::new()
        .prefix("miaplusplus-signin-")
        .tempdir()
        .map_err(|_| NO_WINDOW)?;
    let builder = tauri::WebviewWindowBuilder::new(
        app,
        id.window(),
        tauri::WebviewUrl::External("about:blank".parse().unwrap()),
    )
    .title("myITS")
    .inner_size(960.0, 760.0)
    .visible(true)
    .incognito(true)
    .on_navigation(|url| url.as_str() == "about:blank" || allowed(url));
    #[cfg(target_os = "windows")]
    let builder = builder.data_directory(profile.path().to_owned());
    // Android opens each window in its own Activity; the class is declared in
    // gen/android (SignInActivity.kt), and Back or closing it ends sign-in.
    #[cfg(target_os = "android")]
    let builder = builder.activity_name("SignInActivity");
    let window = builder.build().map_err(|_| NO_WINDOW)?;
    // Set once the session is captured: the window is then closed by us, and
    // its closing must not cancel the identity check that follows.
    let captured = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let close_app = app.clone();
    let closed_by_us = captured.clone();
    window.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Destroyed)
            && !closed_by_us.load(std::sync::atomic::Ordering::SeqCst)
        {
            let app = close_app.clone();
            tauri::async_runtime::spawn_blocking(move || {
                let mut inner = auth(&app);
                let closed = inner.unanswered(Status::new(Phase::SignedOut));
                if let Some(status) = inner.finish(id, closed) {
                    inner.cancel.cancel();
                    drop(inner);
                    publish(&app, status);
                }
            });
        }
    });
    let result = (|| {
        if !active(app, id) {
            return Err("Sign-in was cancelled.".into());
        }
        // Android's WebView cannot set cookies; its shared store keeps them.
        #[cfg(not(target_os = "android"))]
        if let Some(session) = saved {
            storage::restore_cookies(&window, &session)?;
        }
        #[cfg(target_os = "android")]
        drop(saved);
        if !active(app, id) {
            return Err("Sign-in was cancelled.".into());
        }
        window
            .navigate(PORTAL_AUTH.parse().unwrap())
            .map_err(|_| UNREACHABLE)?;
        let deadline = Instant::now() + Duration::from_secs(900);
        let mut failures = 0u32;
        while active(app, id) && Instant::now() < deadline {
            let url = window.url().map_err(|_| "The sign-in window closed.")?;
            if on_portal(&url) && !url.path().starts_with("/api/") {
                match verify(
                    app,
                    &window,
                    id,
                    deadline.min(Instant::now() + Duration::from_secs(18)),
                ) {
                    Ok(status) if status.state == Phase::SignedIn => {
                        let session = capture(&window)?;
                        // Nothing more is needed from the page, so it closes
                        // now instead of after the identity check.
                        captured.store(true, std::sync::atomic::Ordering::SeqCst);
                        close_sign_in(app, &window);
                        return confirm_identity(app, &status, session);
                    }
                    Err(error) => {
                        let mut inner = auth(app);
                        if inner.current(id) {
                            let mut status = inner.status.clone().unwrap();
                            status.message = Some(error);
                            let status = inner.update(status);
                            drop(inner);
                            publish(app, status);
                        }
                    }
                    _ => {}
                }
                failures = failures.saturating_add(1);
                let until = deadline.min(Instant::now() + probe_delay(failures));
                while active(app, id) && Instant::now() < until {
                    std::thread::sleep(POLL);
                }
            } else {
                // Only the window's address is read here, so check often.
                std::thread::sleep(POLL);
            }
        }
        Err("Sign-in was cancelled or timed out. Please try again.".into())
    })();
    // Publish success before Destroyed can cancel it.
    finish(app, id, result, true);
    if !captured.load(std::sync::atomic::Ordering::SeqCst) {
        close_sign_in(app, &window);
    }
    Ok(())
}
/// Closes the sign-in window and brings the app back to the front.
fn close_sign_in(app: &tauri::AppHandle, window: &tauri::WebviewWindow) {
    let _ = window.close();
    #[cfg(target_os = "android")]
    if let Some(activity) = app.try_state::<SignInActivity>() {
        let _ = activity.0.run_mobile_plugin::<()>("finish", ());
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.set_focus();
    }
}
fn finish(
    app: &tauri::AppHandle,
    id: Ticket<Busy>,
    result: AuthResult<(Status, Option<Session>)>,
    persist: bool,
) {
    if !active(app, id) {
        return;
    }
    let prepared = if persist {
        match &result {
            Ok((_, Some(session))) => Some(storage::prepare(session)),
            _ => None,
        }
    } else {
        None
    };
    let mut inner = auth(app);
    if !inner.current(id) {
        return;
    }
    let mut status = match result {
        Ok((status, Some(session))) => {
            let committed = match prepared {
                Some(result) => result.and_then(|prepared| prepared.commit()),
                None => Ok(()),
            };
            match committed {
                Ok(()) => {
                    inner.session = Some(Arc::new(session));
                    status
                }
                Err(error) => Status::error(error),
            }
        }
        Ok((status, None)) => status,
        Err(error) => inner.failed(error),
    };
    let signed_in = status.state == Phase::SignedIn;
    if status.state == Phase::SignedOut {
        inner.session = None;
    }
    if signed_in {
        status.apps = apps::all(ConnectionState::Checking);
    }
    let status = inner.finish(id, status).unwrap();
    let live = inner.live();
    drop(inner);
    if status.expired || persist && signed_in {
        snapshot::lock(app);
    }
    publish(app, status);
    if let Some(live) = live {
        launch_apps(app.clone(), live);
    }
}

fn launch_apps(app: tauri::AppHandle, id: Ticket<Live>) {
    let (session, username, cancel, targets) = {
        let inner = auth(&app);
        if !inner.connecting(id) {
            return;
        }
        let Some(session) = inner.session.clone() else {
            return;
        };
        let status = inner.status.as_ref().unwrap();
        let targets = status
            .apps
            .iter()
            .filter(|item| item.state == ConnectionState::Checking)
            .map(|item| item.app)
            .collect::<Vec<_>>();
        (
            session,
            status.username.clone().unwrap_or_default(),
            inner.cancel.clone(),
            targets,
        )
    };
    for target in targets {
        let app = app.clone();
        let session = session.clone();
        let username = username.clone();
        let cancel = cancel.clone();
        tauri::async_runtime::spawn(async move {
            let mut result = Connection::connect(target, &session, &username, cancel.clone())
                .await
                .map(|mut connection| {
                    if target == App::Classroom {
                        connection.calendar = Some(calendar_session(&session, &username, &cancel));
                    }
                    connection
                });
            // One service can turn a sign-in down that ITS still takes. Only
            // when ITS refuses it as well does signing in again help.
            let mut expired = false;
            if result
                .as_ref()
                .is_err_and(|error| error == apps::LOGIN_REQUIRED)
            {
                let context = apps::Context::new(cancel);
                expired = apps::central_rejected(&session, &context).await == Ok(true);
                result = Err(apps::unfinished("session"));
            }
            let mut inner = auth(&app);
            if !inner.connecting(id) {
                return;
            }
            if expired {
                let status = inner.expire(id);
                drop(inner);
                if let Some(status) = status {
                    publish(&app, status);
                    tauri::async_runtime::spawn_blocking(move || snapshot::lock(&app));
                }
                return;
            }
            let mut status = inner.status.clone().unwrap();
            let (phase, message) = match result {
                Ok(connection) => {
                    if target == App::Mia {
                        status.degree = connection.degree.clone();
                    }
                    inner.clients.insert(target, Arc::new(connection));
                    (ConnectionState::Connected, None)
                }
                Err(message) => (ConnectionState::Failed, Some(message)),
            };
            if let Some(item) = status.apps.iter_mut().find(|item| item.app == target) {
                item.state = phase;
                item.message = message;
            }
            let status = inner.update(status);
            drop(inner);
            publish(&app, status);
        });
    }
}
/// Classroom's second session, for its slow calendars. It signs in only once
/// the first one has: Classroom tells the student about every sign-in from an
/// address other than the last one's, and two at the same moment both count.
fn calendar_session(
    session: &Arc<Session>,
    username: &str,
    cancel: &CancellationToken,
) -> apps::CalendarSession {
    let (session, username, cancel) = (session.clone(), username.to_owned(), cancel.clone());
    let calendar: apps::CalendarSession = futures_util::FutureExt::shared(Box::pin(async move {
        Connection::connect(App::Classroom, &session, &username, cancel)
            .await
            .ok()
            .map(Arc::new)
    }));
    tauri::async_runtime::spawn(calendar.clone());
    calendar
}
fn retry_failed(status: &mut Status) -> bool {
    if status
        .apps
        .iter()
        .any(|item| item.state == ConnectionState::Checking)
    {
        return false;
    }
    let mut changed = false;
    for item in &mut status.apps {
        if item.state == ConnectionState::Failed {
            item.state = ConnectionState::Checking;
            item.message = None;
            changed = true;
        }
    }
    changed
}

/// Runs a data request on the current connection and reports service expiry.
async fn app_request<T, F, Fut>(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    target: App,
    run: F,
) -> AuthResult<T>
where
    F: FnOnce(Arc<Connection>, apps::Context) -> Fut,
    Fut: std::future::Future<Output = AuthResult<T>>,
{
    authorize(window)?;
    let (id, connection, context) = app_connection(app, target)?;
    let result = run(Arc::clone(&connection), context).await;
    let expiry = match target {
        App::Classroom => classroom::SESSION_EXPIRED,
        App::Mia => mia::SESSION_EXPIRED,
        App::Kemahasiswaan => student_connect::SESSION_EXPIRED,
    };
    let expired = result.as_ref().is_err_and(|error| error == expiry);
    finish_app_request(
        app,
        target,
        id,
        &connection,
        expired.then_some(expiry),
        false,
    )?;
    result
}

#[tauri::command]
pub async fn classroom_get_timeline(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    force: Option<bool>,
) -> AuthResult<classroom::ClassroomTimeline> {
    app_request(
        &app,
        &window,
        App::Classroom,
        |connection, context| async move {
            connection
                .classroom_timeline(force.unwrap_or(false), &context)
                .await
        },
    )
    .await
}

#[tauri::command]
pub async fn classroom_get_submissions(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    known: Vec<classroom::KnownAssignment>,
) -> AuthResult<classroom::ClassroomSubmissions> {
    if known.len() > 500 {
        return Err("Too many assignments to check at once.".into());
    }
    app_request(&app, &window, App::Classroom, |connection, context| async move {
        connection.classroom_submissions(&known, &context).await
    })
    .await
}

#[tauri::command]
pub async fn classroom_get_finished(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    known: Vec<u64>,
    older: Option<bool>,
) -> AuthResult<classroom::ClassroomFinished> {
    if known.len() > 500 {
        return Err("Too many deadlines to compare at once.".into());
    }
    app_request(
        &app,
        &window,
        App::Classroom,
        |connection, context| async move {
            connection
                .classroom_finished(&known, older.unwrap_or(false), &context)
                .await
        },
    )
    .await
}

#[tauri::command]
pub async fn classroom_get_courses(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Vec<classroom::ClassroomCourse>> {
    app_request(
        &app,
        &window,
        App::Classroom,
        |connection, context| async move { connection.classroom_course_list(&context).await },
    )
    .await
}

#[tauri::command]
pub async fn classroom_get_materials(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<classroom::ClassroomMaterials> {
    app_request(
        &app,
        &window,
        App::Classroom,
        |connection, context| async move { connection.classroom_materials(&context).await },
    )
    .await
}

#[tauri::command]
pub async fn classroom_get_announcements(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<classroom::ClassroomAnnouncements> {
    app_request(
        &app,
        &window,
        App::Classroom,
        |connection, context| async move { connection.classroom_announcements(&context).await },
    )
    .await
}

#[tauri::command]
pub async fn mia_get_schedule(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Vec<mia::MiaCourse>> {
    app_request(&app, &window, App::Mia, |connection, context| async move {
        connection.mia_schedule(&context).await
    })
    .await
}

#[tauri::command]
pub async fn classroom_get_material_page(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    url: String,
) -> AuthResult<material_io::MaterialPageContent> {
    app_request(
        &app,
        &window,
        App::Classroom,
        |connection, context| async move { connection.classroom_material_page(&url, &context).await },
    )
    .await
}

#[tauri::command]
pub async fn classroom_download_material(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    url: String,
    suggested_name: Option<String>,
) -> AuthResult<material_io::DownloadedMaterial> {
    // Android saves into the app cache first; see android_downloads.rs.
    #[cfg(target_os = "android")]
    let download_dir = crate::android_downloads::staging(&app)?;
    #[cfg(not(target_os = "android"))]
    let download_dir = app
        .path()
        .download_dir()
        .map_err(|_| "Could not locate your Downloads folder.".to_string())?;
    // Like `app_request`, with the time a download needs. Classroom may be
    // connected again meanwhile, and a file saved by then still counts.
    authorize(&window)?;
    let (id, connection, context) = app_connection(&app, App::Classroom)?;
    let result = connection
        .classroom_download_material(
            &url,
            suggested_name.as_deref(),
            &download_dir,
            &context.for_download(),
        )
        .await;
    let expired = result
        .as_ref()
        .is_err_and(|error| error == classroom::SESSION_EXPIRED);
    finish_app_request(
        &app,
        App::Classroom,
        id,
        &connection,
        expired.then_some(classroom::SESSION_EXPIRED),
        result.is_ok(),
    )?;
    let saved = result?;
    #[cfg(target_os = "android")]
    let saved = {
        let handle = app.clone();
        let (path, filename) = (saved.path, saved.filename);
        let (path, filename) = tauri::async_runtime::spawn_blocking(move || {
            crate::android_downloads::publish(&handle, path, filename)
        })
        .await
        .map_err(|_| "Could not save the file to Downloads.".to_string())??;
        material_io::DownloadedMaterial {
            path,
            filename,
            bytes: saved.bytes,
        }
    };
    Ok(saved)
}

#[tauri::command]
pub async fn mia_get_progress(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Option<mia::AcademicProgress>> {
    app_request(&app, &window, App::Mia, |connection, context| async move {
        connection.mia_progress(&context).await
    })
    .await
}

#[tauri::command]
pub async fn mia_get_teaching_week(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Option<f64>> {
    app_request(&app, &window, App::Mia, |connection, context| async move {
        connection.mia_teaching_week(&context).await
    })
    .await
}

#[tauri::command]
pub async fn mia_get_live_class(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Option<mia::LiveClass>> {
    app_request(&app, &window, App::Mia, |connection, context| async move {
        connection.mia_live_class(&context).await
    })
    .await
}

#[tauri::command]
pub async fn mia_check_in(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    meeting_id: String,
    mode: String,
    code: String,
    latitude: f64,
    longitude: f64,
) -> AuthResult<()> {
    app_request(&app, &window, App::Mia, |connection, context| async move {
        connection
            .mia_check_in(&meeting_id, &mode, &code, latitude, longitude, &context)
            .await
    })
    .await
}

#[tauri::command]
pub async fn mia_get_attendance(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    class_id: Option<String>,
    all_stats: Option<bool>,
) -> AuthResult<mia::Attendance> {
    app_request(&app, &window, App::Mia, |connection, context| async move {
        connection
            .mia_attendance(class_id.as_deref(), all_stats.unwrap_or(false), &context)
            .await
    })
    .await
}

#[tauri::command]
pub async fn mia_get_record(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<mia::MiaRecord> {
    app_request(&app, &window, App::Mia, |connection, context| async move {
        connection.mia_record(&context).await
    })
    .await
}

#[tauri::command]
pub async fn skem_get_progress(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<student_connect::SkemProgress> {
    app_request(
        &app,
        &window,
        App::Kemahasiswaan,
        |connection, context| async move { connection.skem_progress(&context).await },
    )
    .await
}

fn app_connection(
    app: &tauri::AppHandle,
    target: App,
) -> AuthResult<(Ticket<Live>, Arc<Connection>, apps::Context)> {
    let inner = auth(app);
    let live = inner
        .live()
        .ok_or_else(|| match inner.status.as_ref().and_then(Status::shown) {
            Some(_) => UNREACHABLE,
            None => "Sign in to load your dashboard.",
        })?;
    let connection = inner
        .clients
        .get(&target)
        .ok_or("Connect the ITS service and retry.")?;
    Ok((
        live,
        Arc::clone(connection),
        apps::Context::new(inner.cancel.clone()),
    ))
}

fn finish_app_request(
    app: &tauri::AppHandle,
    target: App,
    id: Ticket<Live>,
    connection: &Arc<Connection>,
    expired: Option<&str>,
    saved: bool,
) -> AuthResult<()> {
    let mut inner = auth(app);
    if !inner.accepts(id, target, connection, saved) {
        return Err("The ITS connection changed. Please try again.".into());
    }
    if let Some(message) = expired {
        inner.clients.remove(&target);
        let mut status = inner.status.clone().unwrap();
        if let Some(item) = status.apps.iter_mut().find(|item| item.app == target) {
            item.state = ConnectionState::Failed;
            item.message = Some(message.into());
        }
        let status = inner.update(status);
        drop(inner);
        publish(app, status);
    }
    Ok(())
}

#[tauri::command]
pub async fn auth_connect_apps(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Status> {
    authorize(&window)?;
    let mut inner = auth(&app);
    let live = inner.live().ok_or("Please sign in first.")?;
    let mut status = inner.status.clone().ok_or("Please sign in first.")?;
    if !retry_failed(&mut status) {
        return Ok(status);
    }
    let status = inner.update(status);
    drop(inner);
    publish(&app, status.clone());
    launch_apps(app, live);
    Ok(status)
}
/// Asks ITS whose saved sign-in this is. When that fails, or takes longer
/// than a moment, the app can open on the data it saved last.
async fn restore(
    app: &tauri::AppHandle,
    id: Ticket<Busy>,
    session: &Session,
    cancel: CancellationToken,
) -> AuthResult<Status> {
    let mut answer = std::pin::pin!(async {
        apps::portal_identity(session, cancel)
            .await
            .and_then(|body| identity(&body))
    });
    let result = match tokio::time::timeout(PATIENCE, &mut answer).await {
        Ok(result) => result,
        Err(_) => {
            // On its own: a keyring that asks for a password takes its time,
            // and ITS may answer meanwhile.
            tauri::async_runtime::spawn(show_saved(app.clone(), id));
            answer.await
        }
    };
    if result
        .as_ref()
        .is_err_and(|error| error != apps::LOGIN_REQUIRED)
    {
        show_saved(app.clone(), id).await;
    }
    result
}
/// Tells the app whose data it saved last, unless it shows that already.
async fn show_saved(app: tauri::AppHandle, id: Ticket<Busy>) {
    let shown = |inner: &Inner| {
        inner
            .status
            .as_ref()
            .is_some_and(|status| status.shown().is_some())
    };
    if shown(&auth(&app)) {
        return;
    }
    let handle = app.clone();
    let saved = tauri::async_runtime::spawn_blocking(move || snapshot::account(&handle)).await;
    if let Ok(Some(account)) = saved {
        let status = auth(&app).offline(id, account);
        if let Some(status) = status {
            publish(&app, status);
        }
    }
}
fn launch(app: tauri::AppHandle, id: Ticket<Busy>, mode: Mode) {
    if mode == Mode::Interactive {
        tauri::async_runtime::spawn_blocking(move || {
            if let Err(error) = run(&app, id) {
                finish(&app, id, Err(error), true);
            }
        });
    } else {
        let (cancel, known) = {
            let inner = auth(&app);
            (inner.cancel.clone(), inner.session.clone())
        };
        tauri::async_runtime::spawn(async move {
            // Checking again needs no second look into the system's keyring,
            // which may ask for a password.
            let saved = match known {
                Some(session) => Ok(Ok(Some(Arc::unwrap_or_clone(session)))),
                None => tauri::async_runtime::spawn_blocking(storage::load).await,
            };
            let result = match saved {
                Ok(Ok(Some(session))) => {
                    // Keep the seed on network failure without treating it as authenticated.
                    if !auth(&app).remember(id, &session) {
                        return;
                    }
                    restore(&app, id, &session, cancel)
                        .await
                        .map(|status| (status, Some(session)))
                }
                Ok(Ok(None)) => Ok((Status::new(Phase::SignedOut), None)),
                Ok(Err(error)) => Err(error),
                Err(_) => Err("Could not load the saved ITS session.".into()),
            };
            let result = match result {
                Err(error) if error == apps::LOGIN_REQUIRED => Ok((Status::expired(), None)),
                result => result,
            };
            tauri::async_runtime::spawn_blocking(move || finish(&app, id, result, false));
        });
    }
}
/// Requests to ITS apps carry the webview's own browser user agent.
#[tauri::command]
pub fn auth_set_browser_agent(window: tauri::WebviewWindow, agent: String) -> AuthResult<()> {
    authorize(&window)?;
    if apps::set_browser_agent(&agent) {
        Ok(())
    } else {
        Err("Invalid user agent.".into())
    }
}

#[tauri::command]
pub async fn auth_get_status(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Status> {
    authorize(&window)?;
    let mut inner = auth(&app);
    if let Some(status) = &inner.status {
        return Ok(status.clone());
    }
    let (id, status) = inner.begin(Phase::Checking).unwrap();
    drop(inner);
    publish(&app, status.clone());
    launch(app, id, Mode::Restore);
    Ok(status)
}
/// Checks the saved sign-in again after ITS could not be asked about it, so
/// that a start before the network is up needs nothing from the student.
#[tauri::command]
pub async fn auth_check_again(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Status> {
    authorize(&window)?;
    let mut inner = auth(&app);
    let last = inner.status.clone().unwrap_or_default();
    if !last.unchecked {
        return Ok(last);
    }
    let Some((id, status)) = inner.check_again() else {
        return Ok(last);
    };
    drop(inner);
    publish(&app, status.clone());
    launch(app, id, Mode::Restore);
    Ok(status)
}
#[tauri::command]
pub async fn auth_start_login(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Status> {
    authorize(&window)?;
    let mut inner = auth(&app);
    let Some((id, status)) = inner.begin(Phase::SigningIn) else {
        let status = inner.status.clone().unwrap();
        let window = label(inner.generation);
        drop(inner);
        if status.state == Phase::SigningIn
            && let Some(w) = app.get_webview_window(&window)
        {
            let _ = w.set_focus();
        }
        return Ok(status);
    };
    drop(inner);
    publish(&app, status.clone());
    launch(app, id, Mode::Interactive);
    Ok(status)
}
async fn reset(app: tauri::AppHandle, forget: bool) -> AuthResult<Status> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut inner = auth(&app);
        if inner.phase() == Some(Phase::SigningOut) {
            return Err("ITS sign-out is in progress. Please wait.".into());
        }
        if !forget && !inner.busy() {
            return Ok(inner
                .status
                .clone()
                .unwrap_or_else(|| Status::new(Phase::SignedOut)));
        }
        let old_id = inner.generation;
        inner.cancel_work();
        // Serialize deletion with login commits so reset cannot erase a newer session.
        let cleared = if forget {
            inner.session = None;
            snapshot::clear(&app);
            storage::clear()
        } else {
            Ok(())
        };
        let next = match &cleared {
            Ok(()) => inner.unanswered(Status::new(Phase::SignedOut)),
            Err(error) => Status::error(error.clone()),
        };
        let status = inner.update(next);
        drop(inner);
        publish(&app, status.clone());
        if let Some(w) = app.get_webview_window(&label(old_id)) {
            let _ = w.close();
        }
        cleared.map(|()| status)
    })
    .await
    .map_err(|_| "Could not complete this action. Please retry.".to_string())?
}
#[tauri::command]
pub async fn auth_cancel_login(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Status> {
    authorize(&window)?;
    reset(app, false).await
}
fn logout_status(
    previous: Status,
    revoked: AuthResult<()>,
    clear: impl FnOnce() -> AuthResult<()>,
) -> Status {
    match revoked.and_then(|()| clear()) {
        // The sign-in page says it already; a lingering note only adds noise.
        Ok(()) => Status::new(Phase::SignedOut),
        Err(message) => Status {
            message: Some(message),
            ..previous
        },
    }
}
#[tauri::command]
pub async fn auth_forget_session(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Status> {
    authorize(&window)?;
    reset(app, true).await
}
#[tauri::command]
pub async fn auth_logout(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Status> {
    authorize(&window)?;
    let mut inner = auth(&app);
    let mut previous = inner
        .status
        .clone()
        .unwrap_or_else(|| Status::new(Phase::SignedOut));
    for item in &mut previous.apps {
        item.state = ConnectionState::Failed;
        item.message = Some("Reconnect to check this sign-in.".into());
    }
    let session = inner.session.clone();
    let Some((id, mut status)) = inner.begin(Phase::SigningOut) else {
        return Ok(previous);
    };
    status.name = previous.name.clone();
    status.username = previous.username.clone();
    status.apps = previous.apps.clone();
    let status = inner.update(status);
    drop(inner);
    publish(&app, status.clone());
    let cancel = auth(&app).cancel.clone();
    tauri::async_runtime::spawn(async move {
        let result=match session {
            Some(session)=>logout::invalidate(session,cancel).await,
            None=>Err("No saved session is available to invalidate. Reset saved sign-in to remove local data.".into()),
        };
        tauri::async_runtime::spawn_blocking(move || {
            let mut inner = auth(&app);
            if !inner.current(id) {
                return;
            }
            let next = logout_status(previous, result, storage::clear);
            if next.state == Phase::SignedOut {
                snapshot::clear(&app);
                inner.session = None;
            }
            let next = inner.finish(id, next).unwrap();
            drop(inner);
            publish(&app, next);
        });
    });
    Ok(status)
}

#[tauri::command]
pub async fn snapshot_load(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> AuthResult<Option<snapshot::SnapshotEnvelope>> {
    authorize(&window)?;
    let username = auth(&app)
        .status
        .as_ref()
        .and_then(Status::shown)
        .map(str::to_owned);
    let Some(username) = username else {
        return Ok(None);
    };
    tauri::async_runtime::spawn_blocking(move || snapshot::load(&app, &username))
        .await
        .map_err(|_| "Could not load snapshot.".into())
}

#[tauri::command]
pub async fn snapshot_save(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    data: serde_json::Value,
) -> AuthResult<()> {
    authorize(&window)?;
    let status = auth(&app).status.clone().unwrap_or_default();
    let (Phase::SignedIn, Some(username)) = (status.state, status.username) else {
        return Ok(());
    };
    let account = Account {
        username,
        name: status.name,
        degree: status.degree,
    };
    tauri::async_runtime::spawn_blocking(move || snapshot::save(&app, &account, data))
        .await
        .map_err(|_| "Could not save snapshot.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_restore_keeps_the_seed_without_granting_authentication() {
        let session = Session {
            version: 1,
            cookies: vec![(
                "https://my.its.ac.id/".into(),
                "session=test; Secure; HttpOnly".into(),
            )],
        };
        let mut inner = Inner::default();
        // Without one read from the keyring there is nothing to check again.
        let closed = || Status::new(Phase::SignedOut);
        assert!(!inner.unanswered(closed()).unchecked);
        let (id, _) = inner.begin(Phase::Checking).unwrap();
        assert!(inner.remember(id, &session));
        assert!(inner.live().is_none());
        assert!(inner.unanswered(closed()).unchecked);
        let status = inner.unanswered(Status::error("Temporary network error".into()));
        assert!(status.unchecked && status.state == Phase::Error);
        inner.finish(id, status);
        assert!(inner.session.is_some());
        let (next, _) = inner.begin(Phase::SigningIn).unwrap();
        assert!(inner.session.is_some());
        assert!(!inner.remember(id, &session));
        assert!(inner.current(next));
    }
    #[test]
    fn saved_data_shows_until_its_answers_and_is_never_a_sign_in() {
        let session = Session {
            version: 1,
            cookies: vec![],
        };
        let account = || Account {
            username: "5025231000".into(),
            name: Some("Student".into()),
            degree: Some("S2".into()),
        };
        let states = |status: &Status| {
            status
                .apps
                .iter()
                .map(|item| item.state)
                .collect::<Vec<_>>()
        };
        let mut inner = Inner::default();
        let (id, _) = inner.begin(Phase::Checking).unwrap();
        inner.remember(id, &session);
        let slow = inner.offline(id, account()).unwrap();
        assert_eq!(slow.state, Phase::Checking);
        assert_eq!(slow.shown(), Some("5025231000"));
        assert_eq!(states(&slow), [ConnectionState::Checking; 3]);
        assert!(inner.live().is_none());
        let failed = inner.failed("ITS took too long to answer.".into());
        let failed = inner.finish(id, failed).unwrap();
        assert!(failed.state == Phase::Error && failed.unchecked);
        assert_eq!(failed.shown(), Some("5025231000"));
        assert_eq!(failed.degree.as_deref(), Some("S2"));
        assert_eq!(states(&failed), [ConnectionState::Failed; 3]);
        assert!(inner.live().is_none());
        // An account that is found too late changes nothing.
        assert!(inner.offline(id, account()).is_none());
        // Another check leaves what is on screen as it is.
        let (id, again) = inner.check_again().unwrap();
        assert_eq!(again.state, Phase::Checking);
        assert_eq!(again.shown(), failed.shown());
        assert_eq!(again.message, failed.message);
        assert_eq!(states(&again), states(&failed));
        assert!(!again.unchecked && inner.live().is_none());
        assert!(inner.check_again().is_none());
        let ended = inner.finish(id, Status::expired()).unwrap();
        assert!(ended.shown().is_none());
    }
    #[test]
    fn saved_data_goes_with_a_sign_in_that_starts_anew() {
        let mut inner = Inner::default();
        let account = Account {
            username: "5025231000".into(),
            name: None,
            degree: None,
        };
        let (id, _) = inner.begin(Phase::Checking).unwrap();
        inner.offline(id, account).unwrap();
        // Without a saved sign-in there is nobody the data could belong to.
        assert!(inner.failed("Temporary error".into()).shown().is_none());
        inner.finish(id, Status::error("Temporary error".into()));
        let (id, _) = inner.begin(Phase::SigningIn).unwrap();
        assert!(inner.failed("The window closed.".into()).shown().is_none());
        assert!(
            inner
                .unanswered(Status::new(Phase::SignedOut))
                .shown()
                .is_none()
        );
        let confirmed = Status {
            username: Some("5025239999".into()),
            ..Status::new(Phase::SignedIn)
        };
        assert_eq!(
            inner.finish(id, confirmed).unwrap().shown(),
            Some("5025239999")
        );
        let (_, leaving) = inner.begin(Phase::SigningOut).unwrap();
        assert!(leaving.shown().is_none());
    }
    #[test]
    fn an_expired_sign_in_stops_its_work_and_asks_for_a_new_one() {
        let session = Session {
            version: 1,
            cookies: vec![],
        };
        let mut inner = Inner::default();
        let (id, _) = inner.begin(Phase::Checking).unwrap();
        inner.remember(id, &session);
        inner.finish(id, Status::new(Phase::SignedIn));
        let live = inner.live().unwrap();
        let work = inner.cancel.clone();
        let status = inner.expire(live).unwrap();
        assert_eq!(status.state, Phase::SignedOut);
        assert_eq!(status.message.as_deref(), Some(apps::LOGIN_REQUIRED));
        assert!(status.expired);
        assert!(work.is_cancelled());
        assert!(inner.session.is_none());
        // A service that finds out later changes nothing, nor does one that
        // still belongs to the sign-in before this one.
        assert!(inner.expire(live).is_none());
        let (id, _) = inner.begin(Phase::SigningIn).unwrap();
        inner.finish(id, Status::new(Phase::SignedIn));
        assert!(inner.expire(live).is_none());
        assert!(inner.live().is_some());
    }
    #[test]
    fn retries_preserve_successful_connections() {
        let mut status = Status {
            apps: apps::all(ConnectionState::Checking),
            ..Status::new(Phase::SignedIn)
        };
        status.apps[0].state = ConnectionState::Connected;
        status.apps[1].state = ConnectionState::Failed;
        assert!(!retry_failed(&mut status));
        status.apps[2].state = ConnectionState::Connected;
        assert!(retry_failed(&mut status));
        assert_eq!(status.apps[0].state, ConnectionState::Connected);
        assert_eq!(status.apps[1].state, ConnectionState::Checking);
        assert_eq!(status.apps[2].state, ConnectionState::Connected);
    }
    #[test]
    fn replacing_an_attempt_cancels_its_network_work() {
        let mut inner = Inner::default();
        let (id, _) = inner.begin(Phase::SigningIn).unwrap();
        let cancel = inner.cancel.clone();
        inner.finish(id, Status::new(Phase::SignedIn));
        inner.begin(Phase::SigningOut).unwrap();
        assert!(cancel.is_cancelled());
        assert!(!inner.cancel.is_cancelled());
    }
    #[test]
    fn hostless_cookies_count_only_where_the_platform_omits_domains() {
        let cookies = || {
            vec![
                tauri::webview::Cookie::parse("other=1".to_owned()).unwrap(),
                tauri::webview::Cookie::parse("session=central".to_owned()).unwrap(),
            ]
        };
        let session = session_from(cookies(), true).unwrap();
        assert_eq!(session.cookies.len(), 1);
        assert_eq!(session.cookies[0].0, "https://my.its.ac.id/");
        let cookie = tauri::webview::Cookie::parse(session.cookies[0].1.clone()).unwrap();
        assert_eq!(cookie.name(), "session");
        assert_eq!(cookie.value(), "central");
        assert!(session_from(cookies(), false).is_err());
    }
    #[test]
    fn dev_origins_are_local_or_private_only() {
        let origin = |url: &str| local_origin(&url.parse().unwrap());
        assert!(origin("tauri://localhost"));
        assert!(origin("http://tauri.localhost"));
        assert!(origin("http://127.0.0.1:1420"));
        assert!(origin("http://192.168.1.20:1420"));
        assert!(origin("http://10.0.2.2:1420"));
        assert!(!origin("http://8.8.8.8:1420"));
        assert!(!origin("http://192.168.1.20:8080"));
        assert!(!origin("http://evil.example:1420"));
    }
    #[test]
    fn snapshots_keep_only_the_exact_central_sso_cookie() {
        let session = Session {
            version: 1,
            cookies: vec![
                (
                    "https://portal.its.ac.id/".into(),
                    "myits_portal_api_session=portal; Path=/".into(),
                ),
                (
                    "https://its.ac.id/".into(),
                    "AMCV_AdobeOrg=analytics; Path=/".into(),
                ),
                (
                    "https://mia.its.ac.id/".into(),
                    "myits_academics_session=mia; Path=/".into(),
                ),
                (
                    "https://my.its.ac.id/".into(),
                    "session=central; Domain=my.its.ac.id; Path=/".into(),
                ),
            ],
        };
        let minimal = session.central_only().unwrap();
        assert_eq!(minimal.cookies.len(), 1);
        assert_eq!(minimal.cookies[0].0, "https://my.its.ac.id/");
        let cookie = tauri::webview::Cookie::parse(minimal.cookies[0].1.clone()).unwrap();
        assert_eq!(cookie.name(), "session");
        assert_eq!(cookie.value(), "central");
        assert!(cookie.domain().is_none());
        assert_eq!(cookie.secure(), Some(true));
        assert_eq!(cookie.http_only(), Some(true));
        for (origin, raw) in [
            ("http://my.its.ac.id/", "session=test"),
            ("https://portal.its.ac.id/", "session=test"),
            ("https://my.its.ac.id/", "session=test; Domain=.its.ac.id"),
            ("https://my.its.ac.id/", "session=test; Path=/authorize"),
            ("https://my.its.ac.id/", "session=test; Max-Age=0"),
            (
                "https://my.its.ac.id/",
                "session=test; Expires=Thu, 01 Jan 1970 00:00:00 GMT",
            ),
        ] {
            assert!(
                Session {
                    version: 1,
                    cookies: vec![(origin.into(), raw.into())]
                }
                .central_only()
                .is_err()
            );
        }
    }
    #[test]
    fn sign_out_and_reset_reject_late_app_connections() {
        let mut inner = Inner::default();
        let (id, _) = inner.begin(Phase::SigningIn).unwrap();
        inner.finish(id, Status::new(Phase::SignedIn));
        let live = inner.live().unwrap();
        assert!(inner.connecting(live));
        let (logout, _) = inner.begin(Phase::SigningOut).unwrap();
        assert!(!inner.connecting(live));
        assert!(inner.live().is_none());
        inner.finish(logout, Status::new(Phase::SignedOut));
        assert!(!inner.connecting(live));
    }
    #[test]
    fn a_live_ticket_belongs_to_one_sign_in() {
        let mut inner = Inner::default();
        let (first, _) = inner.begin(Phase::SigningIn).unwrap();
        inner.finish(first, Status::new(Phase::SignedIn));
        let old = inner.live().unwrap();
        let (again, _) = inner.begin(Phase::SigningIn).unwrap();
        // A finished operation's ticket no longer finishes anything.
        assert!(inner.finish(first, Status::new(Phase::SignedOut)).is_none());
        inner.finish(again, Status::new(Phase::SignedIn));
        let new = inner.live().unwrap();
        assert!(inner.connecting(new));
        assert!(!inner.connecting(old));
    }
    #[test]
    fn a_saved_file_outlasts_a_reconnect_but_an_answer_does_not() {
        let session = Session {
            version: 1,
            cookies: vec![(
                "https://my.its.ac.id/".into(),
                "session=test; Secure; HttpOnly".into(),
            )],
        };
        let connect =
            || Arc::new(Connection::new(&session, "https://classroom.its.ac.id/").unwrap());
        let mut inner = Inner::default();
        let (id, _) = inner.begin(Phase::SigningIn).unwrap();
        inner.finish(id, Status::new(Phase::SignedIn));
        let live = inner.live().unwrap();
        let used = connect();
        let accepts = |inner: &Inner| {
            [false, true].map(|saved| inner.accepts(live, App::Classroom, &used, saved))
        };
        inner.clients.insert(App::Classroom, Arc::clone(&used));
        assert_eq!(accepts(&inner), [true, true]);
        // Classroom was connected again, or still is being, meanwhile.
        inner.clients.insert(App::Classroom, connect());
        assert_eq!(accepts(&inner), [false, true]);
        inner.clients.remove(&App::Classroom);
        assert_eq!(accepts(&inner), [false, true]);
        // Signing out ends both.
        inner.begin(Phase::SigningOut).unwrap();
        assert_eq!(accepts(&inner), [false, false]);
    }
    #[test]
    fn verification_retries_back_off_and_are_bounded() {
        assert_eq!(probe_delay(1), Duration::from_millis(500));
        assert_eq!(probe_delay(2), Duration::from_secs(1));
        assert_eq!(probe_delay(5), Duration::from_secs(8));
        assert_eq!(probe_delay(7), Duration::from_secs(30));
        assert_eq!(probe_delay(100), Duration::from_secs(30));
    }
    #[test]
    fn logout_only_clears_local_state_after_confirmed_remote_revocation() {
        let previous = Status {
            username: Some("test-student".into()),
            ..Status::new(Phase::SignedIn)
        };
        let failed = logout_status(previous.clone(), Err("Server unavailable".into()), || {
            panic!("Must retain the vault to retry")
        });
        assert_eq!(failed.state, Phase::SignedIn);
        assert_eq!(failed.username, previous.username);
        let failed = logout_status(previous.clone(), Ok(()), || {
            Err("Vault deletion failed".into())
        });
        assert_eq!(failed.state, Phase::SignedIn);
        let done = logout_status(previous, Ok(()), || Ok(()));
        assert_eq!(done.state, Phase::SignedOut);
        assert!(done.username.is_none());
        assert!(done.message.is_none());
    }
    #[test]
    fn sign_out_blocks_new_login_and_stale_success() {
        let mut inner = Inner::default();
        let (old, _) = inner.begin(Phase::SigningIn).unwrap();
        inner.finish(old, Status::new(Phase::SignedIn));
        let (id, _) = inner.begin(Phase::SigningOut).unwrap();
        assert!(inner.begin(Phase::SigningIn).is_none());
        assert!(inner.finish(old, Status::new(Phase::SignedIn)).is_none());
        assert!(inner.finish(id, Status::new(Phase::SignedOut)).is_some());
    }
    #[test]
    fn only_approved_https_origins_are_allowed() {
        assert!(allowed(&"https://my.its.ac.id/authorize".parse().unwrap()));
        assert!(allowed(
            &"https://login.microsoftonline.com/common".parse().unwrap()
        ));
        for url in [
            "http://portal.its.ac.id/",
            "https://its.ac.id.evil.test/",
            "https://notits.ac.id/",
        ] {
            assert!(!allowed(&url.parse().unwrap()));
        }
    }
    #[test]
    fn concurrent_attempts_share_one_worker() {
        let mut state = Inner::default();
        let (id, status) = state.begin(Phase::Checking).unwrap();
        assert!(state.begin(Phase::Checking).is_none());
        assert!(state.begin(Phase::SigningIn).is_none());
        assert!(state.current(id));
        assert_eq!(status.revision, 1);
    }
    #[test]
    fn cancellation_invalidates_old_results_without_overwriting_a_new_attempt() {
        let mut state = Inner::default();
        let (old, _) = state.begin(Phase::SigningIn).unwrap();
        state.generation += 1;
        state.update(Status::new(Phase::SignedOut));
        let (new, _) = state.begin(Phase::SigningIn).unwrap();
        assert!(state.finish(old, Status::new(Phase::SignedIn)).is_none());
        assert!(state.current(new));
        assert!(state.finish(new, Status::new(Phase::SignedIn)).is_some());
        assert!(!state.current(new));
    }
    #[test]
    fn revision_orders_event_and_command_results() {
        let mut state = Inner::default();
        let (id, initial) = state.begin(Phase::Checking).unwrap();
        let done = state.finish(id, Status::new(Phase::SignedIn)).unwrap();
        assert!(done.revision > initial.revision);
    }
    #[test]
    fn verification_does_not_accept_redirects_or_missing_identity() {
        for http in [302, 401, 403] {
            assert_eq!(
                decode_reply(&serde_json::json!({"http":http}))
                    .unwrap()
                    .unwrap()
                    .state,
                Phase::SignedOut
            );
        }
        assert!(decode_reply(&serde_json::json!({"http":200})).is_err());
        assert!(decode_reply(&serde_json::json!({"http":200,"preferred_username":" "})).is_err());
        assert!(decode_reply(&serde_json::json!({"http":503})).is_err());
        assert!(decode_reply(&serde_json::Value::Null).unwrap().is_none());
        assert_eq!(
            decode_reply(
                &serde_json::json!({"http":200,"preferred_username":"test-student","name":"Test"})
            )
            .unwrap()
            .unwrap()
            .state,
            Phase::SignedIn
        );
    }

    #[test]
    fn sign_in_keeps_only_the_account_the_portal_confirms() {
        let account = |name: &str| Status {
            username: Some(name.into()),
            ..Status::new(Phase::SignedIn)
        };
        assert!(same_account(&account("5025231000"), &account("5025231000")));
        assert!(same_account(&account("Student"), &account("student")));
        assert!(!same_account(
            &account("5025231000"),
            &account("5025231999")
        ));
        assert!(!same_account(
            &Status::new(Phase::SignedIn),
            &account("5025231000")
        ));
    }
}
