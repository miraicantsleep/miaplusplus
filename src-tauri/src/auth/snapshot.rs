//! What was loaded last, encrypted with a key from the credential store: the
//! app opens with it at once, and shows it while ITS cannot be reached.
use super::storage;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::Manager;
use zeroize::Zeroizing;

const MAGIC: &[u8; 4] = b"MIAS";
const VERSION: u8 = 1;
const HEADER_LEN: usize = 4 + 1 + NONCE_LEN;
const MAX_SNAPSHOT_BYTES: usize = 8 * 1024 * 1024;
const MAX_AGE_MS: u64 = 7 * 24 * 60 * 60 * 1000;
const FILENAME: &str = "snapshot-v1.enc";
/// Whose snapshot opens without ITS, see [`account`].
const ACCOUNT_FILENAME: &str = "account-v1.enc";
/// Unlike a snapshot's, so neither file can be passed off as the other.
const ACCOUNT_AAD: &[u8] = b"miaplusplus-account-v1";

static FILE_LOCK: Mutex<()> = Mutex::new(());

/// The student a snapshot belongs to, as ITS named them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Account {
    pub username: String,
    pub name: Option<String>,
    pub degree: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotEnvelope {
    pub saved_at: u64,
    pub data: Value,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

fn aad_bytes(username: &str) -> Vec<u8> {
    let mut aad = Vec::with_capacity(24 + username.len());
    aad.extend_from_slice(b"miaplusplus-snapshot-v1:");
    aad.extend_from_slice(username.trim().to_ascii_lowercase().as_bytes());
    aad
}

fn encrypt(key_bytes: &[u8; 32], aad: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, String> {
    if plaintext.len() > MAX_SNAPSHOT_BYTES {
        return Err("Snapshot exceeds the maximum size.".into());
    }
    let unbound = UnboundKey::new(&AES_256_GCM, key_bytes)
        .map_err(|_| "Could not initialize snapshot encryption.")?;
    let key = LessSafeKey::new(unbound);
    let mut nonce_bytes = [0u8; NONCE_LEN];
    getrandom::fill(&mut nonce_bytes).map_err(|_| "Could not generate snapshot nonce.")?;
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    let mut buffer = plaintext.to_vec();
    key.seal_in_place_append_tag(nonce, Aad::from(aad), &mut buffer)
        .map_err(|_| "Could not encrypt snapshot.")?;

    let mut out = Vec::with_capacity(HEADER_LEN + buffer.len());
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&buffer);
    Ok(out)
}

fn decrypt(key_bytes: &[u8; 32], aad: &[u8], blob: &[u8]) -> Result<Zeroizing<Vec<u8>>, String> {
    if blob.len() < HEADER_LEN + AES_256_GCM.tag_len() || blob.len() > MAX_SNAPSHOT_BYTES + 1024 {
        return Err("Invalid snapshot size.".into());
    }
    if &blob[..4] != MAGIC || blob[4] != VERSION {
        return Err("Unsupported snapshot format.".into());
    }
    let nonce_bytes: [u8; NONCE_LEN] = blob[5..HEADER_LEN]
        .try_into()
        .map_err(|_| "Invalid snapshot nonce.")?;
    let unbound = UnboundKey::new(&AES_256_GCM, key_bytes)
        .map_err(|_| "Could not initialize snapshot decryption.")?;
    let key = LessSafeKey::new(unbound);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    let mut in_out = Zeroizing::new(blob[HEADER_LEN..].to_vec());
    let plain = key
        .open_in_place(nonce, Aad::from(aad), &mut in_out)
        .map_err(|_| "Snapshot decryption failed.")?;
    Ok(Zeroizing::new(plain.to_vec()))
}

fn folder(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path().app_cache_dir().ok()
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let parent = path
        .parent()
        .ok_or_else(|| "Could not locate snapshot directory.".to_string())?;
    std::fs::create_dir_all(parent).map_err(|_| "Could not create snapshot directory.")?;
    let mut tmp = tempfile::Builder::new()
        .prefix(".snapshot-")
        .suffix(".tmp")
        .tempfile_in(parent)
        .map_err(|_| "Could not write snapshot.")?;
    tmp.as_file_mut()
        .write_all(bytes)
        .and_then(|()| tmp.as_file_mut().flush())
        .map_err(|_| "Could not write snapshot.")?;
    tmp.persist(path)
        .map_err(|_| "Could not replace snapshot.")?;
    Ok(())
}

fn read(path: &Path, key: &[u8; 32], aad: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let blob = {
        let _guard = FILE_LOCK.lock().ok()?;
        std::fs::read(path).ok()?
    };
    decrypt(key, aad, &blob).ok()
}

fn remove(path: &Path) {
    if let Ok(_guard) = FILE_LOCK.lock() {
        let _ = std::fs::remove_file(path);
    }
}

fn write_in(
    dir: &Path,
    key: &[u8; 32],
    account: &Account,
    envelope: &SnapshotEnvelope,
) -> Result<(), String> {
    let data =
        Zeroizing::new(serde_json::to_vec(envelope).map_err(|_| "Invalid snapshot payload.")?);
    let owner = serde_json::to_vec(account).map_err(|_| "Invalid snapshot payload.")?;
    let data = encrypt(key, &aad_bytes(&account.username), &data)?;
    let owner = encrypt(key, ACCOUNT_AAD, &owner)?;
    let _guard = FILE_LOCK.lock().map_err(|_| "Snapshot lock poisoned.")?;
    write_atomic(&dir.join(FILENAME), &data)?;
    write_atomic(&dir.join(ACCOUNT_FILENAME), &owner)
}

fn load_in(dir: &Path, key: &[u8; 32], username: &str) -> Option<SnapshotEnvelope> {
    let plaintext = read(&dir.join(FILENAME), key, &aad_bytes(username))?;
    let envelope: SnapshotEnvelope = serde_json::from_slice(&plaintext).ok()?;
    let now = now_ms();
    if envelope.saved_at == 0 || now.saturating_sub(envelope.saved_at) > MAX_AGE_MS {
        return None;
    }
    Some(envelope)
}

fn account_in(dir: &Path, key: &[u8; 32]) -> Option<Account> {
    let owner = read(&dir.join(ACCOUNT_FILENAME), key, ACCOUNT_AAD)?;
    let account: Account = serde_json::from_slice(&owner).ok()?;
    load_in(dir, key, &account.username).map(|_| account)
}

pub(super) fn save(app: &tauri::AppHandle, account: &Account, data: Value) -> Result<(), String> {
    let Some(dir) = folder(app) else {
        return Ok(());
    };
    let key = storage::get_or_create_snapshot_key()?;
    let envelope = SnapshotEnvelope {
        saved_at: now_ms(),
        data,
    };
    write_in(&dir, &key, account, &envelope)
}

pub(super) fn load(app: &tauri::AppHandle, username: &str) -> Option<SnapshotEnvelope> {
    let dir = folder(app)?;
    let key = storage::load_snapshot_key().ok()??;
    load_in(&dir, &key, username)
}

/// Whose saved data can be shown while ITS cannot be asked about the saved
/// sign-in. None when there is no data to show.
pub(super) fn account(app: &tauri::AppHandle) -> Option<Account> {
    let dir = folder(app)?;
    let key = storage::load_snapshot_key().ok()??;
    account_in(&dir, &key)
}

/// Saved data opens without ITS only under the sign-in it was saved with, so
/// this comes with the end of one and the start of the next. The data stays
/// for whoever ITS says that is.
pub(super) fn lock(app: &tauri::AppHandle) {
    if let Some(dir) = folder(app) {
        remove(&dir.join(ACCOUNT_FILENAME));
    }
}

pub(super) fn clear(app: &tauri::AppHandle) {
    storage::clear_snapshot_key();
    lock(app);
    if let Some(dir) = folder(app) {
        let path = dir.join(FILENAME);
        remove(&path);
        remove(&path.with_extension("enc.tmp"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_key() -> [u8; 32] {
        let mut key = [0u8; 32];
        getrandom::fill(&mut key).unwrap();
        key
    }

    fn student(username: &str) -> Account {
        Account {
            username: username.into(),
            name: Some("Student".into()),
            degree: Some("S2".into()),
        }
    }

    fn week_12(saved_at: u64) -> SnapshotEnvelope {
        SnapshotEnvelope {
            saved_at,
            data: serde_json::json!({ "week": 12 }),
        }
    }

    #[test]
    fn a_snapshot_opens_for_its_student_and_nobody_else() {
        let (dir, key) = (tempfile::tempdir().unwrap(), test_key());
        write_in(dir.path(), &key, &student("5025231014"), &week_12(now_ms())).unwrap();
        for username in ["5025231014", " 5025231014 "] {
            assert_eq!(
                load_in(dir.path(), &key, username).unwrap().data["week"],
                12
            );
        }
        assert!(load_in(dir.path(), &key, "5025239999").is_none());
        assert!(load_in(dir.path(), &test_key(), "5025231014").is_none());
    }

    #[test]
    fn its_student_is_known_without_its_for_as_long_as_the_data_opens() {
        let (dir, key) = (tempfile::tempdir().unwrap(), test_key());
        let saved = |saved_at| {
            write_in(dir.path(), &key, &student("5025231014"), &week_12(saved_at)).unwrap();
            account_in(dir.path(), &key)
        };
        assert_eq!(saved(now_ms()), Some(student("5025231014")));
        assert_eq!(saved(now_ms() - MAX_AGE_MS - 1000), None);
        assert_eq!(saved(now_ms()), Some(student("5025231014")));
        // The sign-in ended: ITS has to say who this is before it opens.
        remove(&dir.path().join(ACCOUNT_FILENAME));
        assert_eq!(account_in(dir.path(), &key), None);
        assert!(load_in(dir.path(), &key, "5025231014").is_some());
    }

    #[test]
    fn neither_file_can_stand_in_for_the_other_or_for_another_students() {
        let (dir, key) = (tempfile::tempdir().unwrap(), test_key());
        let (data, owner) = (dir.path().join(FILENAME), dir.path().join(ACCOUNT_FILENAME));
        write_in(dir.path(), &key, &student("5025239999"), &week_12(now_ms())).unwrap();
        let other = std::fs::read(&owner).unwrap();
        write_in(dir.path(), &key, &student("5025231014"), &week_12(now_ms())).unwrap();
        std::fs::write(&owner, other).unwrap();
        assert_eq!(account_in(dir.path(), &key), None);
        std::fs::copy(&data, &owner).unwrap();
        assert_eq!(account_in(dir.path(), &key), None);
    }

    #[test]
    fn a_damaged_snapshot_does_not_open() {
        let key = test_key();
        let payload = br#"{"savedAt":1765000000000,"data":{}}"#;
        let mut blob = encrypt(&key, ACCOUNT_AAD, payload).unwrap();
        assert_ne!(&blob[HEADER_LEN..HEADER_LEN + payload.len()], payload);
        assert_eq!(
            decrypt(&key, ACCOUNT_AAD, &blob).unwrap().as_slice(),
            payload
        );
        let last = blob.len() - 1;
        blob[last] ^= 0xff;
        assert!(decrypt(&key, ACCOUNT_AAD, &blob).is_err());
    }

    #[test]
    fn snapshot_rejects_oversized_payload() {
        let key = test_key();
        let huge = vec![b'a'; MAX_SNAPSHOT_BYTES + 1];
        assert!(encrypt(&key, ACCOUNT_AAD, &huge).is_err());
    }
}
