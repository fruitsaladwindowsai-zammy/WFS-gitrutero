use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct VaultBlob {
    entries: BTreeMap<String, String>,
}

/// Cross-platform OS credential vault:
/// - Windows: native Windows Credential Manager (`CredWriteW` / `CredReadW` / `CredDeleteW`)
/// - macOS: Keychain (`security`)
/// - Linux: Secret Service (`secret-tool`)
/// - Fallback: machine-keyed sealed blob in user local data dir
#[derive(Debug, Clone)]
pub struct CredentialVault {
    vault_path: PathBuf,
    service_prefix: String,
}

impl CredentialVault {
    pub fn default_vault() -> Self {
        let base = dirs::data_local_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            vault_path: base.join("gitrutero").join("vault.dat"),
            service_prefix: "gitrutero.github".to_string(),
        }
    }

    pub fn backend_label(&self) -> &'static str {
        if cfg!(target_os = "windows") {
            "Windows Credential Manager"
        } else if cfg!(target_os = "macos") {
            "macOS Keychain"
        } else {
            "Linux Secret Service"
        }
    }

    pub fn store_token(&self, account_key: &str, token: &str) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            if self.win_store(account_key, token).is_ok() {
                return Ok(());
            }
        }

        #[cfg(target_os = "macos")]
        {
            let status = Command::new("security")
                .args([
                    "add-generic-password",
                    "-U",
                    "-s",
                    &self.service_prefix,
                    "-a",
                    account_key,
                    "-w",
                    token,
                ])
                .status();
            if matches!(status, Ok(s) if s.success()) {
                return Ok(());
            }
        }

        #[cfg(target_os = "linux")]
        {
            use std::io::Write;
            if let Ok(mut child) = Command::new("secret-tool")
                .args([
                    "store",
                    "--label=GitRutero GitHub Token",
                    "service",
                    &self.service_prefix,
                    "account",
                    account_key,
                ])
                .stdin(std::process::Stdio::piped())
                .spawn()
            {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(token.as_bytes());
                }
                if matches!(child.wait(), Ok(s) if s.success()) {
                    return Ok(());
                }
            }
        }

        let mut blob = self.load_blob();
        blob.entries
            .insert(account_key.to_string(), self.seal(token));
        self.save_blob(&blob)
    }

    pub fn load_token(&self, account_key: &str) -> Option<String> {
        #[cfg(target_os = "windows")]
        {
            if let Some(tok) = self.win_load(account_key) {
                return Some(tok);
            }
        }

        #[cfg(target_os = "macos")]
        {
            if let Ok(out) = Command::new("security")
                .args([
                    "find-generic-password",
                    "-s",
                    &self.service_prefix,
                    "-a",
                    account_key,
                    "-w",
                ])
                .output()
            {
                if out.status.success() {
                    let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !val.is_empty() {
                        return Some(val);
                    }
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            if let Ok(out) = Command::new("secret-tool")
                .args([
                    "lookup",
                    "service",
                    &self.service_prefix,
                    "account",
                    account_key,
                ])
                .output()
            {
                if out.status.success() {
                    let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !val.is_empty() {
                        return Some(val);
                    }
                }
            }
        }

        let blob = self.load_blob();
        blob.entries
            .get(account_key)
            .and_then(|sealed| self.unseal(sealed))
    }

    pub fn delete_token(&self, account_key: &str) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            let _ = self.win_delete(account_key);
        }
        let mut blob = self.load_blob();
        blob.entries.remove(account_key);
        self.save_blob(&blob)
    }

    #[cfg(target_os = "windows")]
    fn target_name(&self, account_key: &str) -> Vec<u16> {
        format!("{}:{}", self.service_prefix, account_key)
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect()
    }

    #[cfg(target_os = "windows")]
    fn win_store(&self, account_key: &str, token: &str) -> Result<(), String> {
        use windows_sys::Win32::Security::Credentials::{
            CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
        };
        let mut target = self.target_name(account_key);
        let mut user: Vec<u16> = account_key
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut secret_bytes = token.as_bytes().to_vec();
        let cred = CREDENTIALW {
            Flags: 0,
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            Comment: std::ptr::null_mut(),
            LastWritten: unsafe { std::mem::zeroed() },
            CredentialBlobSize: secret_bytes.len() as u32,
            CredentialBlob: secret_bytes.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            AttributeCount: 0,
            Attributes: std::ptr::null_mut(),
            TargetAlias: std::ptr::null_mut(),
            UserName: user.as_mut_ptr(),
        };
        let ok = unsafe { CredWriteW(&cred, 0) };
        if ok != 0 {
            Ok(())
        } else {
            Err("CredWriteW failed".into())
        }
    }

    #[cfg(target_os = "windows")]
    fn win_load(&self, account_key: &str) -> Option<String> {
        use windows_sys::Win32::Security::Credentials::{
            CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC,
        };
        let target = self.target_name(account_key);
        let mut pcred: *mut CREDENTIALW = std::ptr::null_mut();
        let ok = unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut pcred) };
        if ok == 0 || pcred.is_null() {
            return None;
        }
        let result = unsafe {
            let cred = &*pcred;
            if cred.CredentialBlob.is_null() || cred.CredentialBlobSize == 0 {
                None
            } else {
                let slice = std::slice::from_raw_parts(
                    cred.CredentialBlob,
                    cred.CredentialBlobSize as usize,
                );
                String::from_utf8(slice.to_vec()).ok()
            }
        };
        unsafe { CredFree(pcred as *const std::ffi::c_void) };
        result
    }

    #[cfg(target_os = "windows")]
    fn win_delete(&self, account_key: &str) -> Result<(), String> {
        use windows_sys::Win32::Security::Credentials::{CredDeleteW, CRED_TYPE_GENERIC};
        let target = self.target_name(account_key);
        let ok = unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) };
        if ok != 0 {
            Ok(())
        } else {
            Err("CredDeleteW failed".into())
        }
    }

    fn machine_key(&self) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(b"gitrutero-vault-v1:");
        if let Some(home) = dirs::home_dir() {
            hasher.update(home.to_string_lossy().as_bytes());
        }
        if let Ok(user) = std::env::var("USERNAME").or_else(|_| std::env::var("USER")) {
            hasher.update(user.as_bytes());
        }
        hasher.finalize().into()
    }

    fn seal(&self, plaintext: &str) -> String {
        let key = self.machine_key();
        let xored: Vec<u8> = plaintext
            .as_bytes()
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ key[i % key.len()])
            .collect();
        STANDARD.encode(xored)
    }

    fn unseal(&self, encoded: &str) -> Option<String> {
        let key = self.machine_key();
        let raw = STANDARD.decode(encoded).ok()?;
        let bytes: Vec<u8> = raw
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ key[i % key.len()])
            .collect();
        String::from_utf8(bytes).ok()
    }

    fn load_blob(&self) -> VaultBlob {
        fs::read_to_string(&self.vault_path)
            .ok()
            .and_then(|s| serde_json::from_str::<VaultBlob>(&s).ok())
            .unwrap_or_default()
    }

    fn save_blob(&self, blob: &VaultBlob) -> Result<(), String> {
        if let Some(parent) = self.vault_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let body = serde_json::to_string_pretty(blob).map_err(|e| e.to_string())?;
        fs::write(&self.vault_path, body).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_and_unseal_roundtrip() {
        let tmp = std::env::temp_dir().join("gitrutero_test_vault.dat");
        let _ = fs::remove_file(&tmp);
        let vault = CredentialVault {
            vault_path: tmp.clone(),
            service_prefix: "gitrutero.test".into(),
        };
        vault
            .store_token("github.com:test_user", "gho_secret_token_123")
            .unwrap();
        assert_eq!(
            vault.load_token("github.com:test_user").as_deref(),
            Some("gho_secret_token_123")
        );
        let _ = vault.delete_token("github.com:test_user");
        let _ = fs::remove_file(&tmp);
    }
}
