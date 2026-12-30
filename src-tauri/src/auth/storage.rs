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
#[cfg(target_os = "linux")]
const NO_SERVICE: &str = "MIA++ found no keyring to keep your sign-in in. Install GNOME Keyring or KWallet, then open MIA++ again.";

// Android and Linux use keyring-core's stores, which mirror keyring's API.
#[cfg(any(target_os = "android", target_os = "linux"))]
use keyring_core as keyring;

#[cfg(not(any(target_os = "android", target_os = "linux")))]
fn entry(account: &str) -> Result<keyring::Entry, String> {
    if !cfg!(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "ios"
    )) {
        return Err("Secure session storage is unavailable on this platform.".into());
    }
    keyring::Entry::new(SERVICE, account).map_err(|_| STORE_ERROR.into())
}
/// The store, once it could be opened in this process.
#[cfg(any(target_os = "android", target_os = "linux"))]
static STORE: std::sync::OnceLock<std::sync::Arc<keyring::CredentialStore>> =
    std::sync::OnceLock::new();
/// The desktop's Secret Service. An entry is found by its service and account
/// alone, so the ones earlier versions saved with more attributes are found
/// and replaced as well.
#[cfg(target_os = "linux")]
fn entry(account: &str) -> Result<keyring::Entry, String> {
    let store = match STORE.get() {
        Some(store) => store,
        None => {
            let store =
                zbus_secret_service_keyring_store::Store::new().map_err(|err| store_error(&err))?;
            STORE.get_or_init(|| store)
        }
    };
    keyring::Entry::new_in_store(store, SERVICE, account).map_err(|_| STORE_ERROR.into())
}
/// SharedPreferences encrypted with an Android Keystore key. Tauri has
/// already initialised the NDK context the store needs, or the background
/// check opened the store with its own context ([`open_android_store`]).
#[cfg(target_os = "android")]
fn entry(account: &str) -> Result<keyring::Entry, String> {
    use android_native_keyring_store::Store;
    let store = match STORE.get() {
        Some(store) => store,
        None => {
            let store = opened(Store::new, || Store::delete(&Default::default()))?;
            STORE.get_or_init(|| store)
        }
    };
    keyring::Entry::new_in_store(store, SERVICE, account).map_err(|_| STORE_ERROR.into())
}
/// Opens the store for the background check, which runs without the app's
/// activity and so without the NDK context. The same store then serves the
/// app if it opens in this process.
#[cfg(target_os = "android")]
pub(crate) fn open_android_store(
    env: &mut jni::JNIEnv,
    context: &jni::objects::JObject,
) -> Result<(), String> {
    use android_native_keyring_store::{AndroidContext, Store, by_store::store::StoreConfig};
    let _guard = STORAGE.lock().map_err(|_| STORE_ERROR)?;
    if STORE.get().is_some() {
        return Ok(());
    }
    let context = AndroidContext::new(env, context).map_err(|_| STORE_ERROR)?;
    let store = opened(
        || Store::new_with_context(context.clone(), StoreConfig::default()),
        || Store::delete_with_context(&context, &Default::default()),
    )?;
    let _ = STORE.set(store);
    Ok(())
}
/// The store, emptied first when its Keystore key is gone: a phone moves the
/// app's files to the next one, but never its keys. Nothing in such a store
/// can be read again, and it would refuse every later sign-in as well.
#[cfg(any(target_os = "android", test))]
fn opened<S>(
    open: impl Fn() -> keyring_core::Result<S>,
    empty: impl FnOnce() -> keyring_core::Result<bool>,
) -> Result<S, String> {
    match open() {
        Err(keyring_core::Error::BadStoreFormat(_)) => empty().and_then(|_| open()),
        store => store,
    }
    .map_err(|_| STORE_ERROR.into())
}
/// Whether the Android store could not decrypt this entry: the Keystore was
/// busy or its key is no longer valid, or the stored bytes are damaged.
#[cfg(any(target_os = "android", test))]
fn unreadable(err: &keyring_core::Error) -> bool {
    matches!(
        err,
        keyring_core::Error::PlatformFailure(_) | keyring_core::Error::BadDataFormat(..)
    )
}
/// Whether this Linux desktop has a keyring service without a default keyring.
/// One that logs its user in by itself often has none until an app asks.
#[cfg(target_os = "linux")]
fn no_keyring(err: &keyring::Error) -> bool {
    matches!(err, keyring::Error::NoStorageAccess(cause)
        if matches!(cause.downcast_ref(), Some(secret_service::Error::NoResult)))
}
/// Asks for a default keyring. The desktop lets the student choose its password.
#[cfg(target_os = "linux")]
fn create_keyring() -> keyring::Result<()> {
    use secret_service::{EncryptionType, blocking::SecretService};
    SecretService::connect(EncryptionType::Dh)
        .and_then(|service| {
            service
                .create_collection("Default keyring", "default")
                .map(|_| ())
        })
        .map_err(|cause| keyring::Error::NoStorageAccess(Box::new(cause)))
}
/// Whether this Linux desktop has no keyring service at all, as with some
/// window managers. The bus reports that only by the name of its error. Some
/// have no bus for one either.
#[cfg(target_os = "linux")]
fn no_service(err: &keyring::Error) -> bool {
    let keyring::Error::PlatformFailure(cause) = err else {
        return false;
    };
    match cause.downcast_ref() {
        Some(secret_service::Error::Unavailable) => true,
        Some(secret_service::Error::Zbus(zbus::Error::Address(_))) => true,
        Some(secret_service::Error::Zbus(zbus::Error::Connection(cause, _))) => {
            cause.kind() == std::io::ErrorKind::NotFound
        }
        Some(cause) => cause
            .to_string()
            .contains("org.freedesktop.DBus.Error.ServiceUnknown"),
        None => false,
    }
}
/// Whether the store only says that nothing is saved under an account.
fn nothing_saved(err: &keyring::Error) -> bool {
    #[cfg(target_os = "linux")]
    if no_keyring(err) {
        return true;
    }
    matches!(err, keyring::Error::NoEntry)
}
fn store_error(_err: &keyring::Error) -> String {
    #[cfg(target_os = "linux")]
    if no_service(_err) {
        return NO_SERVICE.into();
    }
    STORE_ERROR.into()
}
/// What is saved under this account. Android's Keystore can fail for a moment
/// while it is busy, so there an entry that cannot be read is tried once more
/// and then read as absent: the student signs in again instead of seeing a
/// storage error on every launch. It stays until that sign-in replaces it, as
/// the next launch may read it after all.
fn read(account: &str) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
    let entry = entry(account)?;
    let secret = entry.get_secret();
    #[cfg(target_os = "android")]
    let secret = match secret {
        Err(err) if unreadable(&err) => {
            std::thread::sleep(std::time::Duration::from_millis(100));
            match entry.get_secret() {
                Err(err) if unreadable(&err) => return Ok(None),
                secret => secret,
            }
        }
        secret => secret,
    };
    match secret {
        Ok(bytes) => Ok(Some(Zeroizing::new(bytes))),
        Err(err) if nothing_saved(&err) => Ok(None),
        Err(err) => Err(store_error(&err)),
    }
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
    {
        let entry = entry(account)?;
        let saved = entry.set_secret(bytes);
        #[cfg(target_os = "linux")]
        let saved = match saved {
            Err(err) if no_keyring(&err) => create_keyring().and_then(|()| entry.set_secret(bytes)),
            saved => saved,
        };
        saved.map_err(|err| store_error(&err))
    }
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
    let Some(bytes) = read(ACCOUNT)? else {
        return Ok(None);
    };
    if bytes.len() > MAX_SECRET {
        return Err(STORE_ERROR.into());
    }
    let session: Session = serde_json::from_slice(&bytes).map_err(|_| STORE_ERROR)?;
    session.central_only().map(Some)
}
pub(super) fn clear() -> Result<(), String> {
    let _guard = STORAGE.lock().map_err(|_| STORE_ERROR)?;
    if let Ok(entry) = entry(SNAPSHOT_KEY_ACCOUNT) {
        let _ = entry.delete_credential();
    }
    match entry(ACCOUNT)?.delete_credential() {
        Err(err) if !nothing_saved(&err) => Err(store_error(&err)),
        _ => Ok(()),
    }
}

/// Loads the 32-byte snapshot encryption key from the OS keychain, if one exists.
pub(super) fn load_snapshot_key() -> Result<Option<Zeroizing<[u8; 32]>>, String> {
    let _guard = STORAGE.lock().map_err(|_| STORE_ERROR)?;
    let Some(bytes) = read(SNAPSHOT_KEY_ACCOUNT)? else {
        return Ok(None);
    };
    let key = <[u8; 32]>::try_from(bytes.as_slice()).map_err(|_| "Corrupted snapshot key.")?;
    Ok(Some(Zeroizing::new(key)))
}

/// Loads or creates the 32-byte snapshot encryption key in the OS keychain.
pub(super) fn get_or_create_snapshot_key() -> Result<Zeroizing<[u8; 32]>, String> {
    let _guard = STORAGE.lock().map_err(|_| STORE_ERROR)?;
    if let Some(bytes) = read(SNAPSHOT_KEY_ACCOUNT)?
        && let Ok(key) = <[u8; 32]>::try_from(bytes.as_slice())
    {
        return Ok(Zeroizing::new(key));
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
const UNSUPPORTED: &str = "Unsupported saved session. Please sign in again.";
#[cfg(any(not(target_os = "android"), test))]
fn restored_cookie(origin: &str, raw: &str) -> Result<tauri::webview::Cookie<'static>, String> {
    let url = tauri::Url::parse(origin).map_err(|_| UNSUPPORTED)?;
    let host = url
        .host_str()
        .filter(|h| *h == "my.its.ac.id")
        .ok_or(UNSUPPORTED)?;
    if url.scheme() != "https" {
        return Err(UNSUPPORTED.into());
    }
    let mut cookie = tauri::webview::Cookie::parse(raw.to_owned()).map_err(|_| UNSUPPORTED)?;
    if let Some(domain) = cookie.domain() {
        if domain.trim_start_matches('.') != host {
            return Err(UNSUPPORTED.into());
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
            .map_err(|_| UNSUPPORTED)?;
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
    fn a_store_whose_key_is_gone_starts_again_empty() {
        use keyring_core::Error;
        use std::cell::Cell;
        let key_gone = || Error::BadStoreFormat("Keystore key is missing".into());
        let emptied = Cell::new(false);
        let open = || emptied.get().then_some("store").ok_or_else(key_gone);
        let empty = || {
            emptied.set(true);
            Ok(true)
        };
        assert_eq!(opened(open, empty), Ok("store"));
        // When that does not help, it is not tried for ever.
        assert!(opened(|| Err::<(), _>(key_gone()), || Ok(false)).is_err());
        // A failure that can pass costs the student nothing.
        let busy = || Err::<(), _>(Error::PlatformFailure("busy".into()));
        assert!(opened(busy, || panic!("the store was emptied")).is_err());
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
    /// Through the library's own function, so it stops compiling when the two
    /// no longer share one version of the error.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_desktop_without_a_default_keyring_has_nothing_saved() {
        use secret_service::Error;
        use zbus_secret_service_keyring_store::errors::decode_error;
        let none = decode_error(Error::NoResult);
        assert!(no_keyring(&none) && nothing_saved(&none));
        assert_eq!(store_error(&none), STORE_ERROR);
        // A keyring that stays locked may well hold a session.
        for err in [Error::Locked, Error::Prompt] {
            let err = decode_error(err);
            assert!(!no_keyring(&err) && !nothing_saved(&err));
            assert_eq!(store_error(&err), STORE_ERROR);
        }
        let no_bus = zbus::Error::Connection(
            std::sync::Arc::new(std::io::ErrorKind::NotFound.into()),
            Box::new("unix:path=/nowhere".try_into().unwrap()),
        );
        for err in [Error::Unavailable, Error::Zbus(no_bus)] {
            let err = decode_error(err);
            assert!(!nothing_saved(&err));
            assert_eq!(store_error(&err), NO_SERVICE);
        }
    }
    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
    #[test]
    #[cfg_attr(target_os = "linux", ignore = "needs a desktop with a keyring")]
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
