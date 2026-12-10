//! Where the device is, for check-in, when the webview cannot say.
//!
//! On Windows the webview asks the system's own location service, which
//! works. On Linux it asks GeoClue, which hands a position to an app only
//! through a desktop agent (missing on tiling window managers and on some
//! distributions) and answers first with an IP guess kilometres off.
//! Browsers on Linux do what this module does instead: read the access
//! points NetworkManager has seen and ask a location service where they are.
//! The service is beaconDB, the one GeoClue itself uses.
//!
//! On macOS, WKWebView refuses geolocation outright (wry does not answer its
//! permission request there), so this module asks Core Location directly.

use serde::Serialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;

const LOOKUP_URL: &str = "https://api.beacondb.net/v1/geolocate";
/// A lookup on one access point would pin down that one network's owner,
/// so the service asks for at least two.
const MIN_ACCESS_POINTS: usize = 2;
/// Strongest access points sent in one lookup, keeping crowded areas compact.
const MAX_ACCESS_POINTS: usize = 64;
const MAX_RESPONSE_BYTES: usize = 64 * 1024;
const NOT_ENOUGH_APS: &str =
    "Not enough nearby Wi-Fi networks were found to estimate your location.";
const NOT_IN_DATABASE: &str = "Nearby Wi-Fi networks are not in the location database yet.";
const SERVICE_UNREACHABLE: &str =
    "Could not reach the Wi-Fi location service. Check your connection and try again.";
const LOOKUP_ERROR: &str = "Your location could not be found from nearby Wi-Fi.";

#[derive(Debug, Clone, PartialEq)]
pub struct AccessPoint {
    pub mac: String,
    /// NetworkManager's strength, 0–100.
    pub strength: u8,
    pub ssid: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Fix {
    pub latitude: f64,
    pub longitude: f64,
    /// Radius in metres.
    pub accuracy: f64,
}

fn parse_mac(mac: &str) -> Option<[u8; 6]> {
    let bytes = mac.as_bytes();
    if bytes.len() != 17 {
        return None;
    }
    let mut octets = [0u8; 6];
    for (index, slot) in octets.iter_mut().enumerate() {
        let pos = index * 3;
        if index > 0 && bytes[pos - 1] != b':' {
            return None;
        }
        *slot = u8::from_str_radix(mac.get(pos..pos + 2)?, 16).ok()?;
    }
    Some(octets)
}

/// Networks whose owners opted out of location services (`_nomap`) and
/// invalid/multicast addresses are skipped. Locally administered unicast
/// BSSIDs are kept because enterprise multi-SSID campus APs set bit 1;
/// unindexed mobile hotspots are simply ignored by beaconDB.
fn usable(point: &AccessPoint) -> bool {
    let Some(octets) = parse_mac(&point.mac) else {
        return false;
    };
    let multicast = octets[0] & 0b01 != 0;
    let all_zero = octets == [0; 6];
    !multicast && !all_zero && !point.ssid.ends_with("_nomap")
}

/// The request body: access points only, never the IP address.
/// Deduplicates by lowercase MAC (keeping the strongest signal) and sends
/// the strongest access points first.
pub fn request_body(points: &[AccessPoint]) -> Option<Value> {
    let mut best: HashMap<String, u8> = HashMap::new();
    for point in points {
        if !usable(point) {
            continue;
        }
        let mac = point.mac.to_ascii_lowercase();
        best.entry(mac)
            .and_modify(|strength| *strength = (*strength).max(point.strength))
            .or_insert(point.strength);
    }
    if best.len() < MIN_ACCESS_POINTS {
        return None;
    }
    let mut ranked: Vec<(String, u8)> = best.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    ranked.truncate(MAX_ACCESS_POINTS);
    let wifi_access_points: Vec<Value> = ranked
        .into_iter()
        .map(|(mac, strength)| {
            json!({
                "macAddress": mac,
                // NetworkManager's percentage back to an approximate dBm.
                "signalStrength": i32::from(strength) / 2 - 100,
            })
        })
        .collect();
    Some(json!({ "considerIp": false, "wifiAccessPoints": wifi_access_points }))
}

pub fn parse_response(body: &Value) -> Result<Fix, String> {
    let latitude = body["location"]["lat"].as_f64();
    let longitude = body["location"]["lng"].as_f64();
    let accuracy = body["accuracy"].as_f64();
    match (latitude, longitude, accuracy) {
        (Some(latitude), Some(longitude), Some(accuracy))
            if (-90.0..=90.0).contains(&latitude)
                && (-180.0..=180.0).contains(&longitude)
                && accuracy.is_finite()
                && accuracy > 0.0 =>
        {
            Ok(Fix {
                latitude,
                longitude,
                accuracy,
            })
        }
        _ => Err(LOOKUP_ERROR.into()),
    }
}

fn lookup_client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, ()>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(6))
                .timeout(Duration::from_secs(12))
                .user_agent(concat!("MIA++/", env!("CARGO_PKG_VERSION")))
                .build()
                .map_err(|_| ())
        })
        .as_ref()
        .map_err(|()| LOOKUP_ERROR.into())
}

async fn look_up(points: &[AccessPoint]) -> Result<Fix, String> {
    let body = request_body(points).ok_or(NOT_ENOUGH_APS)?;
    let response = lookup_client()?
        .post(LOOKUP_URL)
        .json(&body)
        .send()
        .await
        .map_err(|_| SERVICE_UNREACHABLE)?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(NOT_IN_DATABASE.into());
    }
    let mut response = response.error_for_status().map_err(|_| LOOKUP_ERROR)?;
    if response
        .content_length()
        .is_some_and(|len| len > MAX_RESPONSE_BYTES as u64)
    {
        return Err(LOOKUP_ERROR.into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| LOOKUP_ERROR)? {
        if bytes.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
            return Err(LOOKUP_ERROR.into());
        }
        bytes.extend_from_slice(&chunk);
    }
    let body: Value = serde_json::from_slice(&bytes).map_err(|_| LOOKUP_ERROR)?;
    parse_response(&body)
}

#[cfg(target_os = "linux")]
mod scan {
    use super::AccessPoint;
    use futures_util::{StreamExt, stream};
    use std::collections::HashMap;
    use std::time::Duration;
    use zbus::zvariant::{OwnedObjectPath, Value};
    use zbus::{Connection, Proxy};

    const NM: &str = "org.freedesktop.NetworkManager";
    const NO_WIFI: &str = "This device has no Wi-Fi to locate it with.";
    /// NM_DEVICE_TYPE_WIFI.
    const WIFI: u32 = 2;
    /// A scan older than this is refreshed before it is used.
    const FRESH_MS: i64 = 60_000;
    /// Concurrent D-Bus access-point reads.
    const AP_CONCURRENCY: usize = 16;

    /// Milliseconds since boot (CLOCK_BOOTTIME), the clock NetworkManager
    /// stamps its scans with.
    fn boot_ms() -> i64 {
        let mut now = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: clock_gettime writes one timespec through a valid pointer.
        unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut now) };
        // Both fields are i64 on the 64-bit Linux targets MIA++ ships for.
        now.tv_sec * 1_000 + now.tv_nsec / 1_000_000
    }

    /// Uses the last scan if it is recent; otherwise asks for a new one and
    /// waits up to 2.5 seconds for it. NetworkManager refuses a scan right
    /// after another, or without polkit approval, and the last scan is then
    /// used as it is.
    async fn refresh(device: &Proxy<'_>) {
        let last: i64 = device.get_property("LastScan").await.unwrap_or(-1);
        if last >= 0 && boot_ms() - last < FRESH_MS {
            return;
        }
        let options: HashMap<&str, Value> = HashMap::new();
        if device
            .call_method("RequestScan", &(options,))
            .await
            .is_err()
        {
            return;
        }
        for _ in 0..10 {
            tokio::time::sleep(Duration::from_millis(250)).await;
            if device.get_property::<i64>("LastScan").await.unwrap_or(last) != last {
                return;
            }
        }
    }

    async fn read(bus: &Connection, path: OwnedObjectPath) -> zbus::Result<AccessPoint> {
        let point = Proxy::new(bus, NM, path, "org.freedesktop.NetworkManager.AccessPoint").await?;
        let (ssid, mac, strength) = tokio::join!(
            point.get_property::<Vec<u8>>("Ssid"),
            point.get_property::<String>("HwAddress"),
            point.get_property::<u8>("Strength"),
        );
        Ok(AccessPoint {
            mac: mac?,
            strength: strength?,
            ssid: String::from_utf8_lossy(&ssid.unwrap_or_default()).into_owned(),
        })
    }

    pub async fn access_points() -> Result<Vec<AccessPoint>, String> {
        let bus = Connection::system().await.map_err(|_| NO_WIFI)?;
        let manager = Proxy::new(&bus, NM, "/org/freedesktop/NetworkManager", NM)
            .await
            .map_err(|_| NO_WIFI)?;
        let devices: Vec<OwnedObjectPath> =
            manager.call("GetDevices", &()).await.map_err(|_| NO_WIFI)?;
        let mut points = Vec::new();
        for path in devices {
            let device = Proxy::new(
                &bus,
                NM,
                path.clone(),
                "org.freedesktop.NetworkManager.Device",
            )
            .await;
            if !matches!(device, Ok(ref device) if device.get_property::<u32>("DeviceType").await.ok() == Some(WIFI))
            {
                continue;
            }
            let Ok(wireless) = Proxy::new(
                &bus,
                NM,
                path,
                "org.freedesktop.NetworkManager.Device.Wireless",
            )
            .await
            else {
                continue;
            };
            refresh(&wireless).await;
            let Ok(paths) = wireless
                .call::<_, _, Vec<OwnedObjectPath>>("GetAllAccessPoints", &())
                .await
            else {
                continue;
            };
            let bus = &bus;
            let mut read_stream = stream::iter(paths)
                .map(|path| async move { read(bus, path).await })
                .buffer_unordered(AP_CONCURRENCY);
            while let Some(result) = read_stream.next().await {
                if let Ok(point) = result {
                    points.push(point);
                }
            }
        }
        if points.is_empty() {
            Err(NO_WIFI.into())
        } else {
            Ok(points)
        }
    }
}

/// The device's position from nearby Wi-Fi. Linux only; elsewhere the
/// webview's own location service is better, so this declines.
#[tauri::command]
pub async fn location_from_wifi(window: tauri::WebviewWindow) -> Result<Fix, String> {
    crate::auth::authorize(&window)?;
    #[cfg(target_os = "linux")]
    {
        let points = scan::access_points().await?;
        look_up(&points).await
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = look_up;
        Err("Wi-Fi location is only used on Linux.".into())
    }
}

/// The device's position from Core Location. macOS only; WKWebView there
/// never shares one with the page.
#[tauri::command]
pub async fn location_from_system(window: tauri::WebviewWindow) -> Result<Fix, String> {
    crate::auth::authorize(&window)?;
    #[cfg(target_os = "macos")]
    {
        system::locate(&window).await
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err("System location is only used on macOS.".into())
    }
}

#[cfg(target_os = "macos")]
mod system {
    //! Core Location answers on the thread that created its manager, which
    //! has to run a run loop, so the manager lives on the main thread and the
    //! command waits for its answer.

    use super::Fix;
    use objc2::rc::Retained;
    use objc2::runtime::ProtocolObject;
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
    use objc2_core_location::{
        CLAuthorizationStatus, CLLocation, CLLocationManager, CLLocationManagerDelegate,
        kCLLocationAccuracyBest,
    };
    use objc2_foundation::{NSArray, NSError, NSObject, NSObjectProtocol};
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;
    use tokio::sync::oneshot;

    /// The frontend turns this into its "not allowed" message.
    const DENIED: &str = "denied";
    const UNAVAILABLE: &str = "Your location could not be found. Check that Location Services is on in System Settings › Privacy & Security.";
    /// A Mac has no GPS: it finds itself from the Wi-Fi networks around it.
    const NO_FIX: &str = "Your location could not be found. Turn on Wi-Fi: your Mac finds its location from nearby Wi-Fi networks.";
    const TIMED_OUT: &str = "Finding your location took too long. Try again.";
    /// How long one reading may take once location is allowed.
    const LIMIT: Duration = Duration::from_secs(18);
    /// How long the first-run "Allow location" prompt may stay unanswered.
    /// Time spent on it does not count against `LIMIT`.
    const PROMPT_LIMIT: Duration = Duration::from_secs(120);
    /// `kCLErrorLocationUnknown`.
    const ERROR_UNKNOWN: isize = 0;
    /// `kCLErrorDenied`.
    const ERROR_DENIED: isize = 1;

    type Reply = oneshot::Sender<Result<Fix, String>>;

    pub struct Ivars {
        reply: RefCell<Option<Reply>>,
        /// Told once the reading is requested, which is after any prompt.
        asked: RefCell<Option<oneshot::Sender<()>>>,
    }

    define_class!(
        // SAFETY: NSObject has no subclassing requirements, and Locator does
        // not implement Drop.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[ivars = Ivars]
        struct Locator;

        unsafe impl NSObjectProtocol for Locator {}

        unsafe impl CLLocationManagerDelegate for Locator {
            #[unsafe(method(locationManager:didUpdateLocations:))]
            fn did_update_locations(
                &self,
                _manager: &CLLocationManager,
                locations: &NSArray<CLLocation>,
            ) {
                let Some(location) = locations.lastObject() else {
                    return;
                };
                // SAFETY: plain property reads on a location Core Location gave us.
                let (coordinate, accuracy) =
                    unsafe { (location.coordinate(), location.horizontalAccuracy()) };
                // A negative accuracy marks an invalid reading.
                if accuracy >= 0.0 {
                    self.finish(Ok(Fix {
                        latitude: coordinate.latitude,
                        longitude: coordinate.longitude,
                        accuracy,
                    }));
                }
            }

            #[unsafe(method(locationManager:didFailWithError:))]
            fn did_fail(&self, _manager: &CLLocationManager, error: &NSError) {
                self.finish(Err(match error.code() {
                    ERROR_DENIED => DENIED,
                    ERROR_UNKNOWN => NO_FIX,
                    _ => UNAVAILABLE,
                }
                .into()));
            }

            #[unsafe(method(locationManagerDidChangeAuthorization:))]
            fn did_change_authorization(&self, manager: &CLLocationManager) {
                self.advance(manager);
            }
        }
    );

    impl Locator {
        fn new(mtm: MainThreadMarker, reply: Reply, asked: oneshot::Sender<()>) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(Ivars {
                reply: RefCell::new(Some(reply)),
                asked: RefCell::new(Some(asked)),
            });
            // SAFETY: NSObject's designated initialiser.
            unsafe { msg_send![super(this), init] }
        }

        fn finish(&self, result: Result<Fix, String>) {
            if let Some(reply) = self.ivars().reply.borrow_mut().take() {
                let _ = reply.send(result);
            }
        }

        /// Asks for permission first, then for one reading.
        fn advance(&self, manager: &CLLocationManager) {
            if self.ivars().reply.borrow().is_none() {
                return;
            }
            // SAFETY: Core Location calls on the manager's own (main) thread.
            unsafe {
                match manager.authorizationStatus() {
                    CLAuthorizationStatus::NotDetermined => manager.requestWhenInUseAuthorization(),
                    CLAuthorizationStatus::Denied | CLAuthorizationStatus::Restricted => {
                        self.finish(Err(DENIED.into()))
                    }
                    _ => {
                        if let Some(asked) = self.ivars().asked.borrow_mut().take() {
                            let _ = asked.send(());
                        }
                        manager.requestLocation()
                    }
                }
            }
        }
    }

    /// A request's id, its manager and the delegate the manager answers.
    type Request = (u64, Retained<CLLocationManager>, Retained<Locator>);

    thread_local! {
        /// The request in flight, kept alive until its command lets go.
        static ACTIVE: RefCell<Option<Request>> = const { RefCell::new(None) };
    }
    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn start(id: u64, reply: Reply, asked: oneshot::Sender<()>) {
        let Some(mtm) = MainThreadMarker::new() else {
            let _ = reply.send(Err(UNAVAILABLE.into()));
            return;
        };
        let locator = Locator::new(mtm, reply, asked);
        // SAFETY: created, configured and used on the main thread only.
        let manager = unsafe {
            let manager = CLLocationManager::new();
            manager.setDesiredAccuracy(kCLLocationAccuracyBest);
            manager.setDelegate(Some(ProtocolObject::from_ref(&*locator)));
            manager
        };
        locator.advance(&manager);
        // A newer request replaces an older one, whose command then gives up.
        ACTIVE.with(|active| *active.borrow_mut() = Some((id, manager, locator)));
    }

    fn stop(id: u64) {
        let released = ACTIVE.with(|active| {
            let mut active = active.borrow_mut();
            if active.as_ref().is_some_and(|(current, ..)| *current == id) {
                active.take()
            } else {
                None
            }
        });
        if let Some((_, manager, _)) = released {
            // SAFETY: main thread; detach before the delegate is released.
            unsafe { manager.setDelegate(None) };
        }
    }

    pub async fn locate(window: &tauri::WebviewWindow) -> Result<Fix, String> {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let (reply, answer) = oneshot::channel();
        let (asked, prompted) = oneshot::channel();
        window
            .run_on_main_thread(move || start(id, reply, asked))
            .map_err(|_| UNAVAILABLE.to_string())?;
        let result = wait(prompted, answer).await;
        let _ = window.run_on_main_thread(move || stop(id));
        result
    }

    /// Waits out the permission prompt, if there is one, then the reading.
    async fn wait(
        prompted: oneshot::Receiver<()>,
        mut answer: oneshot::Receiver<Result<Fix, String>>,
    ) -> Result<Fix, String> {
        let read = |answer: Result<Result<Fix, String>, oneshot::error::RecvError>| {
            answer.unwrap_or_else(|_| Err(UNAVAILABLE.into()))
        };
        tokio::select! {
            biased;
            answer = &mut answer => return read(answer),
            // Also ends if the delegate goes away; the reading then fails below.
            _ = prompted => {}
            _ = tokio::time::sleep(PROMPT_LIMIT) => return Err(TIMED_OUT.into()),
        }
        match tokio::time::timeout(LIMIT, answer).await {
            Ok(answer) => read(answer),
            Err(_) => Err(TIMED_OUT.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(mac: &str, strength: u8, ssid: &str) -> AccessPoint {
        AccessPoint {
            mac: mac.into(),
            strength,
            ssid: ssid.into(),
        }
    }

    #[test]
    fn keeps_enterprise_laa_aps_and_filters_invalid_or_nomap() {
        let body = request_body(&[
            // Standard campus OUI APs
            point("E8:10:98:AB:CD:20", 80, "myITS-WiFi"),
            // Enterprise virtual multi-SSID APs with the LAA bit set
            point("0A:D0:F5:E7:3A:81", 92, "ITS-WIFI-TW2"),
            point("EA:D0:F5:E7:3A:7F", 88, "myITS-WiFi"),
            // Duplicate MAC with weaker reading should keep the stronger one
            point("0a:d0:f5:e7:3a:81", 40, "ITS-WIFI-TW2"),
            // Opted out, multicast, all-zero, and malformed MACs are excluded
            point("5C:02:14:93:5C:54", 100, "home_nomap"),
            point("01:80:C2:00:00:00", 100, "multicast"),
            point("00:00:00:00:00:00", 100, "zero"),
            point("not-a-mac", 50, "x"),
            point("E8-10-98-AB-CD-20", 90, "dashes"),
        ])
        .expect("three usable access points");
        assert_eq!(body["considerIp"], false);
        assert_eq!(
            body["wifiAccessPoints"],
            json!([
                { "macAddress": "0a:d0:f5:e7:3a:81", "signalStrength": -54 },
                { "macAddress": "ea:d0:f5:e7:3a:7f", "signalStrength": -56 },
                { "macAddress": "e8:10:98:ab:cd:20", "signalStrength": -60 },
            ])
        );
    }

    #[test]
    fn caps_dense_scans_to_the_strongest_access_points() {
        let points: Vec<AccessPoint> = (0..80u8)
            .map(|i| point(&format!("0A:D0:F5:E7:3A:{i:02X}"), i + 10, "myITS-WiFi"))
            .collect();
        let body = request_body(&points).expect("capped list");
        let list = body["wifiAccessPoints"].as_array().unwrap();
        assert_eq!(list.len(), MAX_ACCESS_POINTS);
        assert_eq!(list[0]["macAddress"], "0a:d0:f5:e7:3a:4f");
    }

    #[test]
    fn one_access_point_is_not_enough_to_ask() {
        assert!(request_body(&[point("E8:10:98:AB:CD:20", 80, "myITS-WiFi")]).is_none());
    }

    #[test]
    fn reads_the_answer_as_the_service_gave_it() {
        // beaconDB's answer for a machine in Teknik Informatika ITS.
        let fix = parse_response(&json!({
            "location": { "lat": -7.279606, "lng": 112.797485 },
            "accuracy": 89
        }))
        .unwrap();
        assert_eq!(
            fix,
            Fix {
                latitude: -7.279606,
                longitude: 112.797485,
                accuracy: 89.0
            }
        );
    }

    #[test]
    fn rejects_answers_that_are_not_a_place() {
        for body in [
            json!({ "error": { "code": 404, "message": "Not found" } }),
            json!({ "location": { "lat": 91.0, "lng": 0.0 }, "accuracy": 10 }),
            json!({ "location": { "lat": 0.0, "lng": 0.0 }, "accuracy": 0 }),
        ] {
            assert!(parse_response(&body).is_err(), "{body}");
        }
    }
}

/// Android: the WebView reads the position, but wry's prompt for it asks
/// again in a loop after a refusal, so the app asks for the permission
/// itself first (LocationPlugin.kt) and only then lets the page look.
#[cfg(target_os = "android")]
pub mod android {
    use std::collections::HashMap;
    use tauri::{Manager, State, WebviewWindow, Wry, plugin::PluginHandle};

    pub struct LocationPermission(PluginHandle<Wry>);

    pub fn init() -> tauri::plugin::TauriPlugin<Wry> {
        tauri::plugin::Builder::new("location-permission")
            .setup(|app, api| {
                let handle =
                    api.register_android_plugin("com.mirai.miaplusplus", "LocationPlugin")?;
                app.manage(LocationPermission(handle));
                Ok(())
            })
            .build()
    }

    /// Asks once if needed; true when at least approximate location is allowed.
    #[tauri::command]
    pub fn location_allowed(
        window: WebviewWindow,
        permission: State<'_, LocationPermission>,
    ) -> Result<bool, String> {
        crate::auth::authorize(&window)?;
        let states = permission
            .0
            .run_mobile_plugin::<HashMap<String, String>>(
                "requestPermissions",
                serde_json::json!({ "permissions": ["location", "coarseLocation"] }),
            )
            .map_err(|_| "Could not ask for location access.")?;
        Ok(["location", "coarseLocation"]
            .iter()
            .any(|alias| states.get(*alias).is_some_and(|state| state == "granted")))
    }
}
