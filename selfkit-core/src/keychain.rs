//! OS keychain for secrets (data key, DB URL, S3 keys): Secret Service on
//! Linux, Credential Manager on Windows. Android uses the Keystore plugin.

use crate::{Error, Result};

const SERVICE: &str = "com.selfkit";

pub const DATA_KEY: &str = "data-key";
pub const PG_URL: &str = "postgres-url";
pub const S3_CONFIG: &str = "s3-config";

/// The keychain service itself isn't there, decided from the keyring error *kind*, not its
/// wording (C96): on Linux the Secret Service backend reports a locked keyring or a
/// dismissed prompt as `NoStorageAccess` and everything else (no Secret Service on D-Bus,
/// no D-Bus) as `PlatformFailure`.
pub use crate::error::KEYCHAIN_UNAVAILABLE as UNAVAILABLE;

fn err(e: keyring::Error) -> Error {
    if cfg!(target_os = "linux") && matches!(e, keyring::Error::PlatformFailure(_)) {
        Error::Keychain(format!("{UNAVAILABLE}{e}"))
    } else {
        Error::Keychain(e.to_string())
    }
}

fn entry(name: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(SERVICE, name).map_err(err)
}

pub fn set(name: &str, secret: &str) -> Result<()> {
    entry(name)?.set_password(secret).map_err(err)
}

pub fn get(name: &str) -> Result<Option<String>> {
    match entry(name)?.get_password() {
        Ok(s) => Ok(Some(s)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(err(e)),
    }
}

pub fn delete(name: &str) -> Result<()> {
    match entry(name)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(err(e)),
    }
}

// ---- keychain first, shared file fallback (C80/C96) --------------------------------------
//
// Desktops without a keychain service (bare i3: no Secret Service) keep secrets in ONE
// 0600 file shared by the apps and the agent: `<data_dir>/sync/secrets.json`, a plain JSON
// object `{name: value}` (the same file and format as selfkit-appsync's `KeychainOrFile`).
// A working keychain always wins; a locked keyring or dismissed prompt is an error, never
// a reason to use the file (C86).

/// The shared fallback file.
pub fn fallback_path() -> std::path::PathBuf {
    crate::paths::data_dir().join("sync").join("secrets.json")
}

/// The keychain service itself is missing (tagged error kind, or the stable D-Bus names
/// for messages that come without the tag).
pub fn is_absent(msg: &str) -> bool {
    if msg.starts_with(UNAVAILABLE) {
        return true;
    }
    let m = msg.to_ascii_lowercase();
    ["org.freedesktop.dbus.error.serviceunknown", "org.freedesktop.dbus.error.namehasnoowner", "org.freedesktop.secrets"]
        .iter()
        .any(|k| m.contains(k))
}

fn file_read(p: &std::path::Path) -> Result<std::collections::BTreeMap<String, String>> {
    match std::fs::read(p) {
        Ok(b) => Ok(serde_json::from_slice(&b)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(e.into()),
    }
}

fn file_write(p: &std::path::Path, m: &std::collections::BTreeMap<String, String>) -> Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec(m)?)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::rename(tmp, p)?;
    Ok(())
}

/// Read from the fallback file at `p`.
pub fn file_get(p: &std::path::Path, name: &str) -> Result<Option<String>> {
    Ok(file_read(p)?.get(name).cloned())
}

/// Write (`Some`) or remove (`None`) one entry of the fallback file at `p`.
pub fn file_set(p: &std::path::Path, name: &str, value: Option<&str>) -> Result<()> {
    let mut m = file_read(p)?;
    let changed = match value {
        Some(v) => m.insert(name.into(), v.into()).as_deref() != Some(v),
        None => m.remove(name).is_some(),
    };
    if changed { file_write(p, &m) } else { Ok(()) }
}

/// Keychain first; the shared file when the keychain has no entry or no service.
pub fn get_or_file(name: &str) -> Result<Option<String>> {
    match get(name) {
        Ok(Some(v)) => Ok(Some(v)),
        Ok(None) => Ok(file_get(&fallback_path(), name).unwrap_or(None)),
        Err(Error::Keychain(e)) if is_absent(&e) => file_get(&fallback_path(), name),
        Err(e) => Err(e),
    }
}

/// Keychain when it works (and the file copy is dropped); the shared 0600 file only when
/// the keychain service is missing. Returns true when the value went to the file.
pub fn set_or_file(name: &str, value: &str) -> Result<bool> {
    match set(name, value) {
        Ok(()) => {
            let _ = file_set(&fallback_path(), name, None);
            Ok(false)
        }
        Err(Error::Keychain(e)) if is_absent(&e) => {
            tracing::warn!("keychain unavailable ({e}); storing {name} in the data folder (0600)");
            file_set(&fallback_path(), name, Some(value))?;
            Ok(true)
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod fallback_file_tests {
    use super::*;

    #[test]
    fn shared_file_round_trip_and_absent_detection() {
        let dir = std::env::temp_dir().join(format!("sk-secrets-{}", std::process::id()));
        let p = dir.join("sync").join("secrets.json");
        file_set(&p, PG_URL, Some("postgres://x@h/db")).unwrap();
        file_set(&p, DATA_KEY, Some("k")).unwrap();
        assert_eq!(file_get(&p, PG_URL).unwrap().as_deref(), Some("postgres://x@h/db"));
        file_set(&p, DATA_KEY, None).unwrap();
        assert_eq!(file_get(&p, DATA_KEY).unwrap(), None);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
        }
        // Same format as selfkit-appsync's FileSecrets (unsealed): a JSON object.
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        assert_eq!(v, serde_json::json!({"postgres-url": "postgres://x@h/db"}));
        assert!(is_absent(&format!("{UNAVAILABLE}no secret service")));
        assert!(is_absent("org.freedesktop.DBus.Error.ServiceUnknown: The name org.freedesktop.secrets was not provided"));
        assert!(!is_absent("No access to the keyring (locked)"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
