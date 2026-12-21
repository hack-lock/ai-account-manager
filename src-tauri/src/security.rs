use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use uuid::Uuid;

use crate::error::{AppError, AppResult};

const LOCK_SALT: &[u8] = b"aam:lock:v1:";
// Salted SHA-256 digest of the startup access lock key (no plaintext secret in binary).
const LOCK_EXPECTED_DIGEST: [u8; 32] = [
    0x5a, 0x45, 0x63, 0xad, 0x7b, 0x71, 0x0c, 0x02, 0xe5, 0x60, 0x81, 0xd0, 0x08, 0x2c, 0x24, 0x45,
    0x48, 0xed, 0x01, 0x1f, 0xd1, 0xc9, 0xa6, 0x5b, 0x77, 0x86, 0x27, 0x2f, 0x0e, 0xe5, 0x7a, 0x2c,
];
const MAX_FAILED_UNLOCK_ATTEMPTS: u32 = 5;
const UNLOCK_COOLDOWN_SECS: u64 = 15;

#[derive(Debug)]
struct LockInner {
    locked: bool,
    failed_attempts: u32,
    cooldown_until: Option<Instant>,
}

/// Process-wide startup & manual lock gate for the desktop application.
#[derive(Debug)]
pub struct AppLockState {
    inner: Mutex<LockInner>,
}

impl Default for AppLockState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppLockState {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(LockInner {
                locked: true,
                failed_attempts: 0,
                cooldown_until: None,
            }),
        }
    }

    pub fn is_locked(&self) -> bool {
        self.inner.lock().map(|g| g.locked).unwrap_or(true)
    }

    pub fn cooldown_remaining_secs(&self) -> u64 {
        let Ok(guard) = self.inner.lock() else {
            return 0;
        };
        guard
            .cooldown_until
            .and_then(|until| until.checked_duration_since(Instant::now()))
            .map(|d| d.as_secs().saturating_add(1))
            .unwrap_or(0)
    }

    pub fn lock(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.locked = true;
        }
    }

    pub fn verify_and_unlock(&self, candidate: &str) -> AppResult<()> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| AppError::Internal("Lock state unavailable.".to_string()))?;

        if let Some(until) = guard.cooldown_until {
            let now = Instant::now();
            if now < until {
                let remaining = until.duration_since(now).as_secs().saturating_add(1);
                return Err(AppError::Validation(format!(
                    "Too many incorrect attempts. Try again in {remaining}s."
                )));
            }
            guard.cooldown_until = None;
            guard.failed_attempts = 0;
        }

        let trimmed = candidate.trim();
        if trimmed.is_empty() || trimmed.len() > 128 {
            return Err(AppError::Validation(
                "Enter a valid access key to unlock.".to_string(),
            ));
        }

        let mut payload = Vec::with_capacity(LOCK_SALT.len() + trimmed.len());
        payload.extend_from_slice(LOCK_SALT);
        payload.extend_from_slice(trimmed.as_bytes());
        let digest = sha256(&payload);

        if ct_eq_32(&digest, &LOCK_EXPECTED_DIGEST) {
            guard.locked = false;
            guard.failed_attempts = 0;
            guard.cooldown_until = None;
            return Ok(());
        }

        guard.failed_attempts = guard.failed_attempts.saturating_add(1);
        if guard.failed_attempts >= MAX_FAILED_UNLOCK_ATTEMPTS {
            guard.cooldown_until = Some(Instant::now() + Duration::from_secs(UNLOCK_COOLDOWN_SECS));
            return Err(AppError::Validation(format!(
                "Incorrect access key. Locked for {UNLOCK_COOLDOWN_SECS}s after repeated attempts."
            )));
        }

        let remaining = MAX_FAILED_UNLOCK_ATTEMPTS - guard.failed_attempts;
        Err(AppError::Validation(format!(
            "Incorrect access key. {remaining} attempt(s) remaining before cooldown."
        )))
    }
}

fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff: u8 = 0;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

/// Standard FIPS 180-4 SHA-256 digest without external crate dependencies.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0x00);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        let vals = [a, b, c, d, e, f, g, h];
        for (idx, val) in vals.into_iter().enumerate() {
            state[idx] = state[idx].wrapping_add(val);
        }
    }

    let mut out = [0u8; 32];
    for (idx, word) in state.into_iter().enumerate() {
        out[idx * 4..idx * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Validate that a string is a canonical UUIDv4 identifier.
pub fn parse_account_uuid(id: &str) -> AppResult<Uuid> {
    let trimmed = id.trim();
    Uuid::parse_str(trimmed)
        .map_err(|_| AppError::Validation("Invalid account identifier.".to_string()))
}

/// Ensure a target path stays strictly inside `base_dir` to prevent path traversal.
pub fn ensure_child_path(base_dir: &Path, child_name: &str) -> AppResult<PathBuf> {
    if child_name.is_empty()
        || child_name.contains('/')
        || child_name.contains('\\')
        || child_name.contains("..")
    {
        return Err(AppError::WipeFailed(
            "Refused unsafe profile path.".to_string(),
        ));
    }

    let candidate = Path::new(child_name);
    let mut components = candidate.components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Ok(base_dir.join(candidate)),
        _ => Err(AppError::WipeFailed(
            "Refused unsafe profile path.".to_string(),
        )),
    }
}

/// Redact common sensitive key-value patterns, query strings, emails, and user home paths
/// before any string reaches logs.
pub fn redact_sensitive(input: &str) -> String {
    let lowered = input.to_ascii_lowercase();
    let sensitive_markers = [
        "password=",
        "password:",
        "cookie:",
        "set-cookie:",
        "authorization:",
        "bearer ",
        "token=",
        "token:",
        "session=",
        "client_secret=",
        "secret=",
        "code=",
    ];
    if sensitive_markers.iter().any(|m| lowered.contains(m)) {
        return "[REDACTED_SENSITIVE_CONTENT]".to_string();
    }

    let tokens: Vec<String> = input.split(' ').map(redact_token).collect();
    redact_windows_user_path(&tokens.join(" "))
}

fn redact_token(token: &str) -> String {
    if token.starts_with("https://") || token.starts_with("http://") {
        if let Some(q_idx) = token.find('?') {
            return format!("{}?[REDACTED_QUERY]", &token[..q_idx]);
        }
        return token.to_string();
    }
    if let Some(at_idx) = token.find('@') {
        let before = &token[..at_idx];
        let after = &token[at_idx + 1..];
        if !before.is_empty() && after.contains('.') && !after.starts_with('@') {
            return "[REDACTED_EMAIL]".to_string();
        }
    }
    token.to_string()
}

fn redact_windows_user_path(input: &str) -> String {
    let mut out = input.to_string();
    for marker in [":\\Users\\", ":\\users\\"] {
        if let Some(idx) = out.find(marker) {
            let after_start = idx + marker.len();
            if let Some(rel_end) = out[after_start..].find(['\\', '/', ' ']) {
                let end = after_start + rel_end;
                out.replace_range(after_start..end, "[REDACTED]");
            } else if after_start < out.len() {
                out.replace_range(after_start.., "[REDACTED]");
            }
        }
    }
    out
}

/// Encrypt bytes at rest using Windows DPAPI scoped to the current Windows user.
#[cfg(windows)]
pub fn protect_bytes(plaintext: &[u8]) -> AppResult<Vec<u8>> {
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    if plaintext.is_empty() {
        return Ok(Vec::new());
    }

    let len = u32::try_from(plaintext.len())
        .map_err(|_| AppError::Crypto("Setting value is too large.".to_string()))?;

    let input = CRYPT_INTEGER_BLOB {
        cbData: len,
        pbData: plaintext.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    // SAFETY: `input` points to valid immutable bytes for the duration of the call,
    // `output` is allocated by DPAPI on success and freed via `LocalFree` below.
    let ok = unsafe {
        CryptProtectData(
            &input,
            ptr::null(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };

    if ok == 0 {
        return Err(AppError::Crypto("DPAPI encryption failed.".to_string()));
    }

    // SAFETY: DPAPI guarantees `output.pbData` is valid for `output.cbData` bytes on success.
    let encrypted = unsafe {
        let slice = std::slice::from_raw_parts(output.pbData, output.cbData as usize);
        let vec = slice.to_vec();
        LocalFree(output.pbData.cast());
        vec
    };

    Ok(encrypted)
}

/// Decrypt bytes previously protected by `protect_bytes` using Windows DPAPI.
#[cfg(windows)]
pub fn unprotect_bytes(ciphertext: &[u8]) -> AppResult<Vec<u8>> {
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    if ciphertext.is_empty() {
        return Ok(Vec::new());
    }

    let len = u32::try_from(ciphertext.len())
        .map_err(|_| AppError::Crypto("Encrypted value is too large.".to_string()))?;

    let input = CRYPT_INTEGER_BLOB {
        cbData: len,
        pbData: ciphertext.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    // SAFETY: `input` points to valid bytes for the duration of the call,
    // `output` is allocated by DPAPI on success and freed via `LocalFree` below.
    let ok = unsafe {
        CryptUnprotectData(
            &input,
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };

    if ok == 0 {
        return Err(AppError::Crypto("DPAPI decryption failed.".to_string()));
    }

    // SAFETY: DPAPI guarantees `output.pbData` is valid for `output.cbData` bytes on success.
    let plaintext = unsafe {
        let slice = std::slice::from_raw_parts(output.pbData, output.cbData as usize);
        let vec = slice.to_vec();
        LocalFree(output.pbData.cast());
        vec
    };

    Ok(plaintext)
}

#[cfg(not(windows))]
pub fn protect_bytes(_plaintext: &[u8]) -> AppResult<Vec<u8>> {
    Err(AppError::Crypto(
        "DPAPI encryption is only supported on Windows.".to_string(),
    ))
}

#[cfg(not(windows))]
pub fn unprotect_bytes(_ciphertext: &[u8]) -> AppResult<Vec<u8>> {
    Err(AppError::Crypto(
        "DPAPI decryption is only supported on Windows.".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_nist_abc_vector() {
        let digest = sha256(b"abc");
        let expected: [u8; 32] = [
            0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
            0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
            0xf2, 0x00, 0x15, 0xad,
        ];
        assert_eq!(digest, expected);
    }

    #[test]
    fn lock_starts_locked_unlocks_with_valid_key_and_relocks() {
        let lock = AppLockState::new();
        assert!(lock.is_locked());

        assert!(lock.verify_and_unlock("wrong-key").is_err());
        assert!(lock.is_locked());

        assert!(lock.verify_and_unlock("HACK-LOCK").is_ok());
        assert!(!lock.is_locked());

        lock.lock();
        assert!(lock.is_locked());
    }

    #[test]
    fn lock_triggers_cooldown_after_repeated_failures() {
        let lock = AppLockState::new();
        for _ in 0..5 {
            assert!(lock.verify_and_unlock("invalid").is_err());
        }
        assert!(lock.cooldown_remaining_secs() > 0);
        // Even the valid key must wait out the cooldown once triggered.
        assert!(lock.verify_and_unlock("HACK-LOCK").is_err());
        assert!(lock.is_locked());
    }

    #[test]
    fn redact_sensitive_masks_emails_queries_and_user_paths() {
        assert_eq!(
            redact_sensitive("user=alice@example.com signed in"),
            "[REDACTED_EMAIL] signed in"
        );
        assert_eq!(
            redact_sensitive("nav https://muse.ai/oauth?code=secret123"),
            "[REDACTED_SENSITIVE_CONTENT]"
        );
        assert_eq!(
            redact_sensitive("nav https://muse.ai/oauth?state=abc123"),
            "nav https://muse.ai/oauth?[REDACTED_QUERY]"
        );
        assert_eq!(
            redact_sensitive(r"path C:\Users\Admin\AppData\Local\data"),
            r"path C:\Users\[REDACTED]\AppData\Local\data"
        );
    }
}
