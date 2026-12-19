use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;

pub(crate) const SERVICE: &str = "ping.desktop";
pub(crate) const PROVIDER_PREFIX: &str = "provider:";
pub(crate) const SEARCH_PARALLEL: &str = "search:parallel";
pub(crate) const SEARCH_EXA: &str = "search:exa";
const PROBE_KEY: &str = "provider:__probe__";

static STORE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SecretSource {
    Keyring,
    Dpapi,
    Unavailable,
}

#[derive(Serialize)]
pub(crate) struct SecretStatus {
    pub source: SecretSource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SecretError {
    InvalidKey,
    Missing,
    Unavailable,
    Store,
}

impl SecretError {
    pub(crate) fn is_unavailable(&self) -> bool {
        matches!(self, Self::Unavailable)
    }
}

impl std::fmt::Display for SecretError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidKey => write!(f, "invalid secret key"),
            Self::Missing => write!(f, "secret not found"),
            Self::Unavailable => write!(f, "secure storage unavailable"),
            Self::Store => write!(f, "secure storage error"),
        }
    }
}

pub(crate) fn provider_secret_key(provider_id: &str) -> String {
    format!("{PROVIDER_PREFIX}{provider_id}")
}

pub(crate) fn is_valid_secret_key(key: &str) -> bool {
    if matches!(key, SEARCH_PARALLEL | SEARCH_EXA) {
        return true;
    }
    let Some(id) = key.strip_prefix(PROVIDER_PREFIX) else {
        return false;
    };
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}

/// Non-reversible hint for the UI: never includes characters from short keys.
pub(crate) fn mask_secret(value: &str) -> String {
    let chars: Vec<char> = value.trim().chars().collect();
    if chars.len() >= 8 {
        let tail: String = chars[chars.len() - 4..].iter().collect();
        format!("••••{tail}")
    } else {
        "••••".into()
    }
}

/// Removes known secret values and auth header lines from error text before it is shown or logged.
/// Secrets shorter than 3 chars are skipped on purpose: replacing them would corrupt unrelated text.
pub(crate) fn redact_text(text: &str, secrets: &[&str]) -> String {
    let mut out = text.to_string();
    for secret in secrets {
        let secret = secret.trim();
        if secret.len() >= 3 && out.contains(secret) {
            out = out.replace(secret, "[redacted]");
        }
    }
    let mut lines = Vec::new();
    for line in out.lines() {
        let lower = line.to_ascii_lowercase();
        let trimmed = lower.trim_start();
        let is_auth_header = trimmed.starts_with("authorization:")
            || trimmed.starts_with("x-api-key:")
            || trimmed.starts_with("proxy-authorization:");
        if is_auth_header {
            if let Some(idx) = line.find(':') {
                lines.push(format!("{}: [redacted]", line[..idx].trim()));
                continue;
            }
        }
        let mut cleaned = line.to_string();
        if let Some(pos) = lower.find("bearer ") {
            let start = pos + "bearer ".len();
            let end = cleaned[start..]
                .find(|c: char| c.is_whitespace())
                .map(|i| start + i)
                .unwrap_or(cleaned.len());
            if end > start {
                cleaned.replace_range(start..end, "[redacted]");
            }
        }
        lines.push(cleaned);
    }
    if out.ends_with('\n') {
        lines.push(String::new());
    }
    lines.join("\n")
}

pub(crate) trait SecretBackend: Send + Sync {
    fn source(&self) -> SecretSource;
    fn probe(&self) -> bool;
    fn get(&self, key: &str) -> Result<Option<String>, SecretError>;
    fn set(&self, key: &str, value: &str) -> Result<(), SecretError>;
    fn delete(&self, key: &str) -> Result<(), SecretError>;
}

pub(crate) struct SecretStore {
    primary: Box<dyn SecretBackend>,
    fallback: Option<Box<dyn SecretBackend>>,
}

impl SecretStore {
    pub(crate) fn new(
        primary: Box<dyn SecretBackend>,
        fallback: Option<Box<dyn SecretBackend>>,
    ) -> Self {
        Self { primary, fallback }
    }

    pub(crate) fn open(config_dir: &Path) -> Self {
        let primary = system_primary_backend();
        let fallback = system_fallback_backend(config_dir);
        Self::new(primary, fallback)
    }

    pub(crate) fn status(&self) -> SecretStatus {
        let source = if self.primary.probe() {
            SecretSource::Keyring
        } else if self.fallback.as_ref().is_some_and(|fallback| fallback.probe()) {
            SecretSource::Dpapi
        } else {
            SecretSource::Unavailable
        };
        SecretStatus { source }
    }

    pub(crate) fn get(&self, key: &str) -> Result<Option<String>, SecretError> {
        if !is_valid_secret_key(key) {
            return Err(SecretError::InvalidKey);
        }
        match self.primary.get(key) {
            Ok(Some(value)) => return Ok(Some(value)),
            Ok(None) => {}
            Err(err) if err.is_unavailable() => {
                return match &self.fallback {
                    Some(fallback) => fallback.get(key),
                    None => Err(SecretError::Unavailable),
                };
            }
            Err(err) => return Err(err),
        }
        match &self.fallback {
            Some(fallback) => match fallback.get(key) {
                Ok(Some(value)) => Ok(Some(value)),
                Ok(None) => Ok(None),
                Err(err) if err.is_unavailable() => Ok(None),
                Err(err) => Err(err),
            },
            None => Ok(None),
        }
    }

    #[cfg(test)]
    pub(crate) fn require(&self, key: &str) -> Result<String, SecretError> {
        self.get(key)?.ok_or(SecretError::Missing)
    }

    pub(crate) fn set(&self, key: &str, value: &str) -> Result<SecretSource, SecretError> {
        if !is_valid_secret_key(key) {
            return Err(SecretError::InvalidKey);
        }
        let value = value.trim();
        if value.is_empty() {
            return Err(SecretError::InvalidKey);
        }
        let result = match self.primary.set(key, value) {
            Ok(()) => Ok(self.primary.source()),
            Err(err) if err.is_unavailable() => match &self.fallback {
                Some(fallback) => fallback.set(key, value).map(|()| fallback.source()),
                None => Err(SecretError::Unavailable),
            },
            Err(err) => Err(err),
        };
        if result.as_ref().is_ok_and(|source| *source == SecretSource::Keyring) {
            if let Some(fallback) = &self.fallback {
                let _ = fallback.delete(key);
            }
        }
        result
    }

    pub(crate) fn delete(&self, key: &str) -> Result<(), SecretError> {
        if !is_valid_secret_key(key) {
            return Err(SecretError::InvalidKey);
        }
        let primary = self.primary.delete(key);
        let fallback = match &self.fallback {
            Some(fallback) => fallback.delete(key),
            None => Ok(()),
        };
        match primary {
            Ok(()) => match fallback {
                Ok(()) => Ok(()),
                Err(err) if err.is_unavailable() => Ok(()),
                Err(err) => Err(err),
            },
            Err(err) => {
                if !err.is_unavailable() {
                    return Err(err);
                }
                match fallback {
                    Ok(()) if self.fallback.is_some() => Ok(()),
                    Ok(()) => Err(err),
                    Err(_) => Err(err),
                }
            }
        }
    }
}

// ---------- System backends ----------

#[cfg(windows)]
fn system_primary_backend() -> Box<dyn SecretBackend> {
    Box::new(KeyringBackend)
}

#[cfg(not(windows))]
fn system_primary_backend() -> Box<dyn SecretBackend> {
    Box::new(UnavailableBackend)
}

#[cfg(windows)]
fn system_fallback_backend(config_dir: &Path) -> Option<Box<dyn SecretBackend>> {
    Some(Box::new(DpapiBackend::new(config_dir.join("secrets.dpapi.json"))))
}

#[cfg(not(windows))]
fn system_fallback_backend(_config_dir: &Path) -> Option<Box<dyn SecretBackend>> {
    None
}

#[cfg(not(windows))]
struct UnavailableBackend;

#[cfg(not(windows))]
impl SecretBackend for UnavailableBackend {
    fn source(&self) -> SecretSource {
        SecretSource::Unavailable
    }

    fn probe(&self) -> bool {
        false
    }

    fn get(&self, _key: &str) -> Result<Option<String>, SecretError> {
        Err(SecretError::Unavailable)
    }

    fn set(&self, _key: &str, _value: &str) -> Result<(), SecretError> {
        Err(SecretError::Unavailable)
    }

    fn delete(&self, _key: &str) -> Result<(), SecretError> {
        Err(SecretError::Unavailable)
    }
}

#[cfg(windows)]
struct KeyringBackend;

#[cfg(windows)]
fn keyring_error(err: keyring::Error) -> SecretError {
    match err {
        keyring::Error::NoEntry => SecretError::Missing,
        keyring::Error::NoStorageAccess(_) | keyring::Error::PlatformFailure(_) => {
            SecretError::Unavailable
        }
        keyring::Error::TooLong(_, _) | keyring::Error::Invalid(_, _) => SecretError::InvalidKey,
        _ => SecretError::Store,
    }
}

#[cfg(windows)]
impl SecretBackend for KeyringBackend {
    fn source(&self) -> SecretSource {
        SecretSource::Keyring
    }

    fn probe(&self) -> bool {
        let _guard = STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let Ok(entry) = keyring::Entry::new(SERVICE, PROBE_KEY) else {
            return false;
        };
        match entry.get_password() {
            Ok(_) => true,
            Err(keyring::Error::NoEntry) => true,
            Err(_) => false,
        }
    }

    fn get(&self, key: &str) -> Result<Option<String>, SecretError> {
        let _guard = STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let entry = keyring::Entry::new(SERVICE, key).map_err(|_| SecretError::InvalidKey)?;
        match entry.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(keyring::Error::NoStorageAccess(_))
            | Err(keyring::Error::PlatformFailure(_)) => Err(SecretError::Unavailable),
            Err(err) => Err(keyring_error(err)),
        }
    }

    fn set(&self, key: &str, value: &str) -> Result<(), SecretError> {
        let _guard = STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let entry = keyring::Entry::new(SERVICE, key).map_err(|_| SecretError::InvalidKey)?;
        entry
            .set_password(value)
            .map_err(keyring_error)
    }

    fn delete(&self, key: &str) -> Result<(), SecretError> {
        let _guard = STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let entry = keyring::Entry::new(SERVICE, key).map_err(|_| SecretError::InvalidKey)?;
        match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(err) => Err(keyring_error(err)),
        }
    }
}

#[cfg(windows)]
struct DpapiBackend {
    path: PathBuf,
}

#[cfg(windows)]
impl DpapiBackend {
    fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn read_map(&self) -> Result<BTreeMap<String, String>, SecretError> {
        if !self.path.exists() {
            return Ok(BTreeMap::new());
        }
        let raw = std::fs::read_to_string(&self.path).map_err(|_| SecretError::Store)?;
        serde_json::from_str(&raw).map_err(|_| SecretError::Store)
    }

    fn write_map(&self, map: &BTreeMap<String, String>) -> Result<(), SecretError> {
        let dir = self.path.parent().ok_or(SecretError::Store)?;
        std::fs::create_dir_all(dir).map_err(|_| SecretError::Store)?;
        let tmp = self.path.with_extension("json.tmp");
        let data = serde_json::to_vec_pretty(map).map_err(|_| SecretError::Store)?;
        if let Err(_) = std::fs::write(&tmp, data) {
            let _ = std::fs::remove_file(&tmp);
            return Err(SecretError::Store);
        }
        std::fs::rename(&tmp, &self.path).map_err(|_| {
            let _ = std::fs::remove_file(&tmp);
            SecretError::Store
        })
    }
}

#[cfg(windows)]
impl SecretBackend for DpapiBackend {
    fn source(&self) -> SecretSource {
        SecretSource::Dpapi
    }

    fn probe(&self) -> bool {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).is_ok()
        } else {
            false
        }
    }

    fn get(&self, key: &str) -> Result<Option<String>, SecretError> {
        let _guard = STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let map = self.read_map()?;
        let Some(encoded) = map.get(key) else {
            return Ok(None);
        };
        let blob = decode_blob(encoded)?;
        let plain = dpapi_unprotect(&blob)?;
        String::from_utf8(plain)
            .map(Some)
            .map_err(|_| SecretError::Store)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), SecretError> {
        let _guard = STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut map = self.read_map()?;
        let blob = dpapi_protect(value.as_bytes())?;
        map.insert(key.to_string(), encode_blob(&blob));
        self.write_map(&map)
    }

    fn delete(&self, key: &str) -> Result<(), SecretError> {
        let _guard = STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut map = self.read_map()?;
        if map.remove(key).is_some() {
            self.write_map(&map)?;
        }
        Ok(())
    }
}

#[cfg(windows)]
fn encode_blob(blob: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(blob)
}

#[cfg(windows)]
fn decode_blob(encoded: &str) -> Result<Vec<u8>, SecretError> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| SecretError::Store)
}

#[cfg(windows)]
fn dpapi_protect(data: &[u8]) -> Result<Vec<u8>, SecretError> {
    dpapi::transform(data, true)
}

#[cfg(windows)]
fn dpapi_unprotect(data: &[u8]) -> Result<Vec<u8>, SecretError> {
    dpapi::transform(data, false)
}

#[cfg(windows)]
mod dpapi {
    use super::SecretError;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            data_in: *const DataBlob,
            description: *const u16,
            entropy: *const DataBlob,
            reserved: *mut core::ffi::c_void,
            prompt: *mut core::ffi::c_void,
            flags: u32,
            data_out: *mut DataBlob,
        ) -> i32;
        fn CryptUnprotectData(
            data_in: *const DataBlob,
            description: *mut *mut u16,
            entropy: *const DataBlob,
            reserved: *mut core::ffi::c_void,
            prompt: *mut core::ffi::c_void,
            flags: u32,
            data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    }

    pub(super) fn transform(data: &[u8], protect: bool) -> Result<Vec<u8>, SecretError> {
        let len = u32::try_from(data.len()).map_err(|_| SecretError::Store)?;
        let input = DataBlob {
            cb_data: len,
            pb_data: data.as_ptr() as *mut u8,
        };
        let mut output = DataBlob {
            cb_data: 0,
            pb_data: std::ptr::null_mut(),
        };
        // flags = 0 is CRYPTPROTECT_UI_FORBIDDEN off with current-user scope.
        let ok = unsafe {
            if protect {
                CryptProtectData(
                    &input,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    0,
                    &mut output,
                )
            } else {
                CryptUnprotectData(
                    &input,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    0,
                    &mut output,
                )
            }
        };
        if ok == 0 {
            return Err(SecretError::Store);
        }
        if output.pb_data.is_null() {
            return Err(SecretError::Store);
        }
        let result = unsafe {
            std::slice::from_raw_parts(output.pb_data, output.cb_data as usize).to_vec()
        };
        unsafe {
            LocalFree(output.pb_data as *mut core::ffi::c_void);
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[derive(Default)]
    struct FakeBackend {
        source: Option<SecretSource>,
        unavailable: AtomicBool,
        probe_ok: AtomicBool,
        values: Mutex<BTreeMap<String, String>>,
    }

    impl FakeBackend {
        fn new(source: SecretSource, probe_ok: bool) -> Self {
            Self {
                source: Some(source),
                unavailable: AtomicBool::new(false),
                probe_ok: AtomicBool::new(probe_ok),
                values: Mutex::new(BTreeMap::new()),
            }
        }
        fn unavailable() -> Self {
            let backend = Self::new(SecretSource::Keyring, false);
            backend.unavailable.store(true, Ordering::SeqCst);
            backend
        }
        fn get_map(&self, key: &str) -> Option<String> {
            self.values.lock().unwrap().get(key).cloned()
        }
    }

    impl SecretBackend for FakeBackend {
        fn source(&self) -> SecretSource {
            self.source.unwrap_or(SecretSource::Unavailable)
        }
        fn probe(&self) -> bool {
            !self.unavailable.load(Ordering::SeqCst) && self.probe_ok.load(Ordering::SeqCst)
        }
        fn get(&self, key: &str) -> Result<Option<String>, SecretError> {
            if self.unavailable.load(Ordering::SeqCst) {
                return Err(SecretError::Unavailable);
            }
            Ok(self.get_map(key))
        }
        fn set(&self, key: &str, value: &str) -> Result<(), SecretError> {
            if self.unavailable.load(Ordering::SeqCst) {
                return Err(SecretError::Unavailable);
            }
            self.values
                .lock()
                .unwrap()
                .insert(key.to_string(), value.to_string());
            Ok(())
        }
        fn delete(&self, key: &str) -> Result<(), SecretError> {
            if self.unavailable.load(Ordering::SeqCst) {
                return Err(SecretError::Unavailable);
            }
            self.values.lock().unwrap().remove(key);
            Ok(())
        }
    }

    fn key() -> String {
        provider_secret_key("openrouter")
    }

    #[test]
    fn keyring_store_maps_missing_and_overwrite() {
        let store = SecretStore::new(
            Box::new(FakeBackend::new(SecretSource::Keyring, true)),
            None,
        );
        assert_eq!(store.require(&key()), Err(SecretError::Missing));
        assert_eq!(store.get(&key()).unwrap(), None);
        assert_eq!(store.set(&key(), "first-key").unwrap(), SecretSource::Keyring);
        assert_eq!(store.get(&key()).unwrap().as_deref(), Some("first-key"));
        assert_eq!(store.set(&key(), "second-key").unwrap(), SecretSource::Keyring);
        assert_eq!(store.require(&key()).unwrap(), "second-key");
        assert_eq!(store.delete(&key()), Ok(()));
        assert_eq!(store.delete(&key()), Ok(()));
        assert_eq!(store.require(&key()), Err(SecretError::Missing));
    }

    #[test]
    fn keyring_unavailable_uses_dpapi_fallback_and_overwrites() {
        let fallback = FakeBackend::new(SecretSource::Dpapi, true);
        let store = SecretStore::new(Box::new(FakeBackend::unavailable()), Some(Box::new(fallback)));
        assert_eq!(store.status().source, SecretSource::Dpapi);
        assert_eq!(store.set(&key(), "fallback-1").unwrap(), SecretSource::Dpapi);
        assert_eq!(store.set(&key(), "fallback-2").unwrap(), SecretSource::Dpapi);
        assert_eq!(store.require(&key()).unwrap(), "fallback-2");
        assert_eq!(store.delete(&key()), Ok(()));
        assert_eq!(store.get(&key()).unwrap(), None);
    }

    #[test]
    fn unavailable_without_fallback_maps_error() {
        let store = SecretStore::new(Box::new(FakeBackend::unavailable()), None);
        assert_eq!(store.status().source, SecretSource::Unavailable);
        assert_eq!(store.get(&key()), Err(SecretError::Unavailable));
        assert_eq!(store.set(&key(), "value"), Err(SecretError::Unavailable));
    }

    #[test]
    fn invalid_keys_and_empty_values_are_rejected() {
        let store = SecretStore::new(
            Box::new(FakeBackend::new(SecretSource::Keyring, true)),
            None,
        );
        assert_eq!(store.get("not-a-key"), Err(SecretError::InvalidKey));
        assert_eq!(store.set("../evil", "v"), Err(SecretError::InvalidKey));
        assert_eq!(store.set(&key(), "   "), Err(SecretError::InvalidKey));
        assert!(is_valid_secret_key(SEARCH_EXA));
        assert!(is_valid_secret_key(&provider_secret_key("custom")));
    }

    #[test]
    fn mask_and_redaction_never_leak_secrets() {
        assert_eq!(mask_secret("sk-or-v1-abcdef123456"), "••••3456");
        assert_eq!(mask_secret("short"), "••••");
        let text = "HTTP 401\nAuthorization: Bearer sk-secret-123\nx-api-key: exa-secret\nerr sk-secret-123";
        let cleaned = redact_text(text, &["sk-secret-123"]);
        assert!(!cleaned.contains("sk-secret-123"));
        assert!(!cleaned.contains("exa-secret"));
        assert!(cleaned.contains("[redacted]"));
        // Short secrets are skipped on purpose so unrelated words are not mangled.
        assert_eq!(redact_text("status ab ok", &["ab"]), "status ab ok");
        assert_eq!(redact_text("status abc ok", &["abc"]), "status [redacted] ok");
    }

    #[cfg(windows)]
    #[test]
    fn corrupted_dpapi_file_reports_store_error() {
        let path = std::env::temp_dir().join(format!(
            "ping-dpapi-corrupt-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(&path, "{ not valid json").unwrap();
        let backend = DpapiBackend::new(path.clone());
        let key = provider_secret_key("openai");
        assert_eq!(backend.get(&key), Err(SecretError::Store));
        assert_eq!(backend.set(&key, "value"), Err(SecretError::Store));
        let _ = std::fs::remove_file(&path);
    }

    #[cfg(windows)]
    #[test]
    fn dpapi_fallback_roundtrip_does_not_store_plaintext() {
        let path = std::env::temp_dir().join(format!(
            "ping-dpapi-test-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let backend = DpapiBackend::new(path.clone());
        let key = provider_secret_key("exa");
        let secret = "exa-plain-secret-value";
        backend.set(&key, secret).unwrap();
        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(!raw.contains(secret), "fallback file must not contain plaintext");
        assert_eq!(backend.get(&key).unwrap().as_deref(), Some(secret));
        backend.set(&key, "overwritten-secret").unwrap();
        assert_eq!(
            backend.get(&key).unwrap().as_deref(),
            Some("overwritten-secret")
        );
        backend.delete(&key).unwrap();
        assert_eq!(backend.get(&key).unwrap(), None);
        let _ = std::fs::remove_file(&path);
    }
}
