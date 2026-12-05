use zeroize::Zeroizing;

#[cfg(windows)]
mod native {
    use super::*;
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_NOT_FOUND},
        Security::Credentials::*,
    };
    use zeroize::Zeroize;

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(Some(0)).collect()
    }
    fn failure() -> String {
        format!("vaultUnavailable: Windows {}", unsafe { GetLastError() })
    }

    pub fn write(target: &str, secret: &[u8]) -> Result<(), String> {
        if secret.is_empty() || secret.len() > 2048 {
            return Err("invalidSecret".to_owned());
        }
        let mut target = wide(target);
        let mut user = wide("Cylearn");
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            CredentialBlobSize: secret.len() as u32,
            CredentialBlob: secret.as_ptr() as *mut u8,
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            UserName: user.as_mut_ptr(),
            ..unsafe { std::mem::zeroed() }
        };
        if unsafe { CredWriteW(&credential, 0) } == 0 {
            Err(failure())
        } else {
            Ok(())
        }
    }

    pub fn read(target: &str) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
        let target = wide(target);
        let mut credential: *mut CREDENTIALW = std::ptr::null_mut();
        if unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut credential) } == 0 {
            return if unsafe { GetLastError() } == ERROR_NOT_FOUND {
                Ok(None)
            } else {
                Err(failure())
            };
        }
        let result = unsafe {
            let size = (*credential).CredentialBlobSize as usize;
            if size > 2048 || (*credential).CredentialBlob.is_null() || size == 0 {
                Err("invalidStoredSecret".to_owned())
            } else {
                let blob = std::slice::from_raw_parts_mut((*credential).CredentialBlob, size);
                let copy = Zeroizing::new(blob.to_vec());
                blob.zeroize();
                Ok(Some(copy))
            }
        };
        unsafe {
            CredFree(credential.cast());
        }
        result
    }

    pub fn delete(target: &str) -> Result<(), String> {
        let target = wide(target);
        if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } != 0
            || unsafe { GetLastError() } == ERROR_NOT_FOUND
        {
            Ok(())
        } else {
            Err(failure())
        }
    }
}

#[cfg(windows)]
pub use native::{delete, read, write};

#[cfg(not(windows))]
pub fn write(_target: &str, _secret: &[u8]) -> Result<(), String> {
    Err("vaultUnsupported".to_owned())
}
#[cfg(not(windows))]
pub fn read(_target: &str) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
    Err("vaultUnsupported".to_owned())
}
#[cfg(not(windows))]
pub fn delete(_target: &str) -> Result<(), String> {
    Err("vaultUnsupported".to_owned())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires an interactive Windows user credential vault; run locally"]
    fn windows_vault_roundtrip_in_an_isolated_test_entry() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let target = format!(
            "io.github.7myo.cylearn:test-vault:{}:{nonce}",
            std::process::id()
        );
        struct Cleanup(String);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = delete(&self.0);
            }
        }
        let _cleanup = Cleanup(target.clone());
        assert!(read(&target).unwrap().is_none());
        write(&target, b"local-test-value").unwrap();
        let value = read(&target).unwrap().unwrap();
        assert!(value.as_slice() == b"local-test-value");
        delete(&target).unwrap();
        assert!(read(&target).unwrap().is_none());
    }
}
