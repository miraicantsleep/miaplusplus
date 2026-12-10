//! Native credential storage for the central ITS session.
use super::Session;
use std::sync::Mutex;
use zeroize::Zeroizing;

static STORAGE: Mutex<()> = Mutex::new(());
const SERVICE: &str = "com.mirai.miaplusplus";
const ACCOUNT: &str = "its-session-v2";
const SNAPSHOT_KEY_ACCOUNT: &str = "snapshot-key-v1";
const MAX_SECRET: usize = 2560;
const STORE_ERROR: &str = "Could not access secure session storage. Please try again.";

// Android uses keyring-core's Keystore-backed store, which mirrors keyring's API.
#[cfg(target_os = "android")]
use keyring_core as keyring;

#[cfg(not(target_os = "android"))]
fn entry(account: &str) -> Result<keyring::Entry, String> {
    if !cfg!(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "ios",
        target_os = "linux"
    )) {
        return Err("Secure session storage is unavailable on this platform.".into());
    }
    keyring::Entry::new(SERVICE, account).map_err(|_| STORE_ERROR.into())
}
#[cfg(target_os = "android")]
static STORE: std::sync::OnceLock<Option<std::sync::Arc<keyring::CredentialStore>>> =
    std::sync::OnceLock::new();
/// SharedPreferences encrypted with an Android Keystore key. Tauri has
/// already initialised the NDK context the store needs, or the background
/// check opened the store with its own context ([`open_android_store`]).
#[cfg(target_os = "android")]
fn entry(account: &str) -> Result<keyring::Entry, String> {
    let store = STORE
        .get_or_init(|| {
            android_native_keyring_store::Store::new()
                .ok()
                .map(|store| store as std::sync::Arc<keyring::CredentialStore>)
        })
        .as_ref()
        .ok_or(STORE_ERROR)?;
    keyring::Entry::new_in_store(store, SERVICE, account).map_err(|_| STORE_ERROR.into())
}
/// Opens the store for the background check, which runs without the app's
/// activity and so without the NDK context. The same store then serves the
/// app if it opens in this process. A failure is not remembered, so the app
/// still opens the store its own way.
#[cfg(target_os = "android")]
pub(crate) fn open_android_store(
    env: &mut jni::JNIEnv,
    context: &jni::objects::JObject,
) -> Result<(), String> {
    use android_native_keyring_store::{AndroidContext, Store, by_store::store::StoreConfig};
    if STORE.get().is_some() {
        return Ok(());
    }
    let context = AndroidContext::new(env, context).map_err(|_| STORE_ERROR)?;
    let store =
        Store::new_with_context(context, StoreConfig::default()).map_err(|_| STORE_ERROR)?;
    let _ = STORE.set(Some(store as std::sync::Arc<keyring::CredentialStore>));
    Ok(())
}
/// Whether the Android store can never read this entry again: its Keystore
/// key was invalidated or is missing (app data restored onto another phone),
/// or the stored bytes are damaged.
#[cfg(any(target_os = "android", test))]
fn unreadable(err: &keyring_core::Error) -> bool {
    matches!(
        err,
        keyring_core::Error::PlatformFailure(_) | keyring_core::Error::BadDataFormat(..)
    )
}
/// Such an entry is dropped and read as absent, so the user signs in again
/// instead of seeing a storage error on every launch.
#[cfg(target_os = "android")]
fn lost(account: &str, err: &keyring::Error) -> bool {
    if !unreadable(err) {
        return false;
    }
    if let Ok(entry) = entry(account) {
        let _ = entry.delete_credential();
    }
    true
}
#[cfg(not(target_os = "android"))]
fn lost(_: &str, _: &keyring::Error) -> bool {
    false
}
fn write(account: &str, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() > MAX_SECRET {
        return Err("The ITS session exceeds the secure storage limit.".into());
    }
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::Security::Credentials::{
            CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredWriteW,
        };
        let target: Vec<u16> = format!("{account}.{SERVICE}")
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let mut credential: CREDENTIALW = unsafe { std::mem::zeroed() };
        credential.Type = CRED_TYPE_GENERIC;
        credential.TargetName = target.as_ptr().cast_mut();
        credential.Persist = CRED_PERSIST_LOCAL_MACHINE;
        credential.CredentialBlobSize = bytes.len() as u32;
        credential.CredentialBlob = bytes.as_ptr().cast_mut();
        // Copy synchronously; keep the session on this device.
        if unsafe { CredWriteW(&credential, 0) } == 0 {
            return Err(STORE_ERROR.into());
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    entry(account)?
        .set_secret(bytes)
        .map_err(|_| STORE_ERROR.into())
}

pub(super) struct PreparedSession(Zeroizing<Vec<u8>>);
impl PreparedSession {
    pub(super) fn commit(self) -> Result<(), String> {
        let _guard = STORAGE.lock().map_err(|_| STORE_ERROR)?;
        write(ACCOUNT, &self.0)
    }
}
pub(super) fn prepare(session: &Session) -> Result<PreparedSession, String> {
    let session = session.central_only()?;
    let bytes = Zeroizing::new(serde_json::to_vec(&session).map_err(|_| STORE_ERROR)?);
    if bytes.len() > MAX_SECRET {
        return Err("The ITS session exceeds the secure storage limit.".into());
    }
    Ok(PreparedSession(bytes))
}
pub(super) fn load() -> Result<Option<Session>, String> {
    let _guard = STORAGE.lock().map_err(|_| STORE_ERROR)?;
    match entry(ACCOUNT)?.get_secret() {
        Ok(bytes) => {
            let bytes = Zeroizing::new(bytes);
            if bytes.len() > MAX_SECRET {
                return Err(STORE_ERROR.into());
            }
            let session: Session = serde_json::from_slice(&bytes).map_err(|_| STORE_ERROR)?;
            session.central_only().map(Some)
        }
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(err) if lost(ACCOUNT, &err) => Ok(None),
        Err(_) => Err(STORE_ERROR.into()),
    }
}
pub(super) fn clear() -> Result<(), String> {
    let _guard = STORAGE.lock().map_err(|_| STORE_ERROR)?;
    let _ = entry(SNAPSHOT_KEY_ACCOUNT).and_then(|e| {
        e.delete_credential()
            .or_else(|err| {
                matches!(err, keyring::Error::NoEntry)
                    .then_some(())
                    .ok_or(err)
            })
            .map_err(|_| STORE_ERROR.into())
    });
    match entry(ACCOUNT)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(STORE_ERROR.into()),
    }
}

/// Loads the 32-byte snapshot encryption key from the OS keychain, if one exists.
pub(super) fn load_snapshot_key() -> Result<Option<Zeroizing<[u8; 32]>>, String> {
    let _guard = STORAGE.lock().map_err(|_| STORE_ERROR)?;
    match entry(SNAPSHOT_KEY_ACCOUNT)?.get_secret() {
        Ok(bytes) => {
            let bytes = Zeroizing::new(bytes);
            let array: [u8; 32] = bytes
                .as_slice()
                .try_into()
                .map_err(|_| "Corrupted snapshot key.".to_string())?;
            Ok(Some(Zeroizing::new(array)))
        }
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(err) if lost(SNAPSHOT_KEY_ACCOUNT, &err) => Ok(None),
        Err(_) => Err(STORE_ERROR.into()),
    }
}

/// Loads or creates the 32-byte snapshot encryption key in the OS keychain.
pub(super) fn get_or_create_snapshot_key() -> Result<Zeroizing<[u8; 32]>, String> {
    let _guard = STORAGE.lock().map_err(|_| STORE_ERROR)?;
    match entry(SNAPSHOT_KEY_ACCOUNT)?.get_secret() {
        Ok(bytes) => {
            let bytes = Zeroizing::new(bytes);
            if let Ok(array) = <[u8; 32]>::try_from(bytes.as_slice()) {
                return Ok(Zeroizing::new(array));
            }
        }
        Err(keyring::Error::NoEntry) => {}
        Err(err) if lost(SNAPSHOT_KEY_ACCOUNT, &err) => {}
        Err(_) => return Err(STORE_ERROR.into()),
    }
    let mut key = Zeroizing::new([0u8; 32]);
    getrandom::fill(key.as_mut()).map_err(|_| "Could not generate snapshot key.")?;
    write(SNAPSHOT_KEY_ACCOUNT, key.as_slice())?;
    Ok(key)
}

pub(super) fn clear_snapshot_key() {
    if let Ok(_guard) = STORAGE.lock()
        && let Ok(entry) = entry(SNAPSHOT_KEY_ACCOUNT)
    {
        let _ = entry.delete_credential();
    }
}

#[cfg(any(not(target_os = "android"), test))]
fn restored_cookie(origin: &str, raw: &str) -> Result<tauri::webview::Cookie<'static>, String> {
    let url = tauri::Url::parse(origin).map_err(|_| "Invalid stored session")?;
    let host = url
        .host_str()
        .filter(|h| *h == "my.its.ac.id")
        .ok_or("Invalid stored session")?;
    if url.scheme() != "https" {
        return Err("Invalid stored session".into());
    }
    let mut cookie =
        tauri::webview::Cookie::parse(raw.to_owned()).map_err(|_| "Invalid stored cookie")?;
    if let Some(domain) = cookie.domain() {
        if domain.trim_start_matches('.') != host {
            return Err("Invalid stored cookie domain".into());
        }
    } else {
        cookie.set_domain(host.to_owned());
    }
    Ok(cookie)
}
// Android's WebView keeps cookies in its own shared store.
#[cfg(not(target_os = "android"))]
pub(super) fn restore_cookies(
    window: &tauri::WebviewWindow,
    session: &Session,
) -> Result<(), String> {
    let session = session.central_only()?;
    for (origin, raw) in &session.cookies {
        window
            .set_cookie(restored_cookie(origin, raw)?)
            .map_err(|_| "Could not restore the user session")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn session(value: &str) -> Session {
        Session {
            version: 1,
            cookies: vec![(
                "https://my.its.ac.id/".into(),
                format!("session={value}; Path=/; Secure; HttpOnly"),
            )],
        }
    }
    #[test]
    fn unreadable_android_entries_read_as_signed_out() {
        use keyring_core::Error;
        let damaged = || Box::new(std::io::Error::other("damaged")) as _;
        assert!(unreadable(&Error::PlatformFailure(damaged())));
        assert!(unreadable(&Error::BadDataFormat(vec![1], damaged())));
        // A locked or missing store is not a lost session.
        assert!(!unreadable(&Error::NoStorageAccess(damaged())));
        assert!(!unreadable(&Error::NoEntry));
    }
    #[test]
    fn preparation_rejects_oversized_or_invalid_sessions() {
        assert!(prepare(&session(&"x".repeat(MAX_SECRET))).is_err());
        assert!(prepare(&session("")).is_err());
        assert!(prepare(&session("test")).is_ok());
    }
    #[test]
    fn restore_rejects_out_of_scope_cookies() {
        for (origin, raw) in [
            ("http://my.its.ac.id/", "session=test"),
            ("https://evil.test/", "session=test"),
            ("https://my.its.ac.id/", "session=test; Domain=evil.test"),
            (
                "https://my.its.ac.id/",
                "session=test; Domain=portal.its.ac.id",
            ),
            ("https://my.its.ac.id/", "session=test; Domain=.its.ac.id"),
        ] {
            assert!(restored_cookie(origin, raw).is_err());
        }
        assert!(restored_cookie("https://my.its.ac.id/", "session=test; Secure; HttpOnly").is_ok());
    }
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    #[test]
    fn native_store_roundtrip_and_replacement() {
        let _guard = STORAGE.lock().unwrap();
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).unwrap();
        let account = format!("test-{nonce:x?}");
        let entry = entry(&account).unwrap();
        struct Cleanup(keyring::Entry);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = self.0.delete_credential();
            }
        }
        let cleanup = Cleanup(entry);
        let before = prepare(&session("before")).unwrap();
        write(&account, &before.0).unwrap();
        drop(prepare(&session("cancelled")).unwrap());
        assert_eq!(cleanup.0.get_secret().unwrap(), *before.0);
        let after = prepare(&session("after")).unwrap();
        write(&account, &after.0).unwrap();
        assert_eq!(cleanup.0.get_secret().unwrap(), *after.0);
        cleanup.0.delete_credential().unwrap();
        assert!(matches!(
            cleanup.0.get_secret(),
            Err(keyring::Error::NoEntry)
        ));
    }
}
