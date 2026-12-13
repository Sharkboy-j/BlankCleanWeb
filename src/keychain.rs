use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::OnceLock,
};

static VAULT: OnceLock<(PathBuf, Aes256Gcm)> = OnceLock::new();

pub fn init(dir: PathBuf, key: &[u8]) -> io::Result<()> {
    fs::create_dir_all(&dir)?;
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| io::ErrorKind::InvalidInput)?;
    VAULT
        .set((dir, cipher))
        .map_err(|_| io::ErrorKind::AlreadyExists.into())
}

fn entry(name: &str) -> io::Result<(PathBuf, &'static Aes256Gcm)> {
    let (dir, cipher) = VAULT.get().ok_or(io::ErrorKind::NotConnected)?;
    let unit = name
        .split_whitespace()
        .last()
        .ok_or(io::ErrorKind::InvalidInput)?;
    if crate::account(Some(unit)).as_deref().ok() != Some(name) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok((dir.join(format!("{unit}.bin")), cipher))
}

pub fn set_generic_password(_: &str, name: &str, bytes: &[u8]) -> io::Result<()> {
    let (path, cipher) = entry(name)?;
    let nonce = rand::random::<[u8; 12]>();
    let sealed = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: bytes,
                aad: name.as_bytes(),
            },
        )
        .map_err(|_| io::ErrorKind::InvalidData)?;
    write_atomic(&path, &[nonce.as_slice(), sealed.as_slice()].concat())
}

pub fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    let pending = path.with_extension(hex::encode(rand::random::<[u8; 12]>()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&pending)?;
    let result = (|| {
        file.write_all(contents)?;
        file.sync_all()?;
        fs::rename(&pending, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(pending);
    }
    result
}

pub fn get_generic_password(_: &str, name: &str) -> io::Result<Vec<u8>> {
    let (path, cipher) = entry(name)?;
    let bytes = fs::read(path)?;
    let (nonce, msg) = bytes
        .split_at_checked(12)
        .ok_or(io::ErrorKind::InvalidData)?;
    cipher
        .decrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg,
                aad: name.as_bytes(),
            },
        )
        .map_err(|_| io::ErrorKind::InvalidData.into())
}

pub fn delete_generic_password(_: &str, name: &str) -> io::Result<()> {
    fs::remove_file(entry(name)?.0)
}

// Expose only the slot ID and model profile to a new browser.
pub fn directory() -> Vec<Value> {
    let Some((dir, _)) = VAULT.get() else {
        return vec![];
    };
    let Ok(files) = fs::read_dir(dir) else {
        return vec![];
    };
    let mut robots: Vec<_> = files
        .flatten()
        .filter_map(|file| {
            let path = file.path();
            if path.extension()?.to_str()? != "bin" {
                return None;
            }
            let unit = path.file_stem()?.to_str()?;
            let name = crate::account(Some(unit)).ok()?;
            let bytes = get_generic_password(crate::SERVICE, &name).ok()?;
            let saved: Value = serde_json::from_slice(&bytes).ok()?;
            Some(json!({"unit":unit,"model":saved["model"].as_str()?}))
        })
        .collect();
    robots.sort_by(|a, b| a["unit"].as_str().cmp(&b["unit"].as_str()));
    robots
}
