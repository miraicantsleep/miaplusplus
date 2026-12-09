//! Keychain-encrypted local workspace snapshot for instant launch and offline viewing.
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

static FILE_LOCK: Mutex<()> = Mutex::new(());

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

fn encrypt(key_bytes: &[u8; 32], username: &str, plaintext: &[u8]) -> Result<Vec<u8>, String> {
    if plaintext.len() > MAX_SNAPSHOT_BYTES {
        return Err("Snapshot exceeds the maximum size.".into());
    }
    let unbound = UnboundKey::new(&AES_256_GCM, key_bytes)
        .map_err(|_| "Could not initialize snapshot encryption.")?;
    let key = LessSafeKey::new(unbound);
    let mut nonce_bytes = [0u8; NONCE_LEN];
    getrandom::fill(&mut nonce_bytes).map_err(|_| "Could not generate snapshot nonce.")?;
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);
    let aad = aad_bytes(username);

    let mut buffer = plaintext.to_vec();
    key.seal_in_place_append_tag(nonce, Aad::from(&aad), &mut buffer)
        .map_err(|_| "Could not encrypt snapshot.")?;

    let mut out = Vec::with_capacity(HEADER_LEN + buffer.len());
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&buffer);
    Ok(out)
}

fn decrypt(
    key_bytes: &[u8; 32],
    username: &str,
    blob: &[u8],
) -> Result<Zeroizing<Vec<u8>>, String> {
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
    let aad = aad_bytes(username);

    let mut in_out = Zeroizing::new(blob[HEADER_LEN..].to_vec());
    let plain = key
        .open_in_place(nonce, Aad::from(&aad), &mut in_out)
        .map_err(|_| "Snapshot decryption failed.")?;
    Ok(Zeroizing::new(plain.to_vec()))
}

fn snapshot_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path()
        .app_cache_dir()
        .ok()
        .map(|dir| dir.join(FILENAME))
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

pub(super) fn save(app: &tauri::AppHandle, username: &str, data: Value) -> Result<(), String> {
    let Some(path) = snapshot_path(app) else {
        return Ok(());
    };
    let envelope = SnapshotEnvelope {
        saved_at: now_ms(),
        data,
    };
    let plaintext =
        Zeroizing::new(serde_json::to_vec(&envelope).map_err(|_| "Invalid snapshot payload.")?);
    let key = storage::get_or_create_snapshot_key()?;
    let encrypted = encrypt(&key, username, &plaintext)?;
    let _guard = FILE_LOCK.lock().map_err(|_| "Snapshot lock poisoned.")?;
    write_atomic(&path, &encrypted)
}

pub(super) fn load(app: &tauri::AppHandle, username: &str) -> Option<SnapshotEnvelope> {
    let path = snapshot_path(app)?;
    let key = storage::load_snapshot_key().ok()??;
    let blob = {
        let _guard = FILE_LOCK.lock().ok()?;
        std::fs::read(&path).ok()?
    };
    let plaintext = decrypt(&key, username, &blob).ok()?;
    let envelope: SnapshotEnvelope = serde_json::from_slice(&plaintext).ok()?;
    let now = now_ms();
    if envelope.saved_at == 0 || now.saturating_sub(envelope.saved_at) > MAX_AGE_MS {
        return None;
    }
    Some(envelope)
}

pub(super) fn clear(app: &tauri::AppHandle) {
    storage::clear_snapshot_key();
    if let Some(path) = snapshot_path(app)
        && let Ok(_guard) = FILE_LOCK.lock()
    {
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("enc.tmp"));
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

    #[test]
    fn snapshot_encrypts_and_roundtrips_for_same_user() {
        let key = test_key();
        let payload = br#"{"savedAt":1765000000000,"data":{"week":12}}"#;
        let blob = encrypt(&key, "5025231014", payload).unwrap();
        assert_ne!(&blob[HEADER_LEN..], payload);
        let decoded = decrypt(&key, "5025231014", &blob).unwrap();
        assert_eq!(decoded.as_slice(), payload);
    }

    #[test]
    fn snapshot_rejects_wrong_user_or_tampered_ciphertext() {
        let key = test_key();
        let payload = br#"{"savedAt":1765000000000,"data":{}}"#;
        let mut blob = encrypt(&key, "5025231014", payload).unwrap();
        assert!(decrypt(&key, "5025239999", &blob).is_err());
        let last = blob.len() - 1;
        blob[last] ^= 0xff;
        assert!(decrypt(&key, "5025231014", &blob).is_err());
    }

    #[test]
    fn snapshot_rejects_oversized_payload() {
        let key = test_key();
        let huge = vec![b'a'; MAX_SNAPSHOT_BYTES + 1];
        assert!(encrypt(&key, "5025231014", &huge).is_err());
    }
}
