//! Profile encryption. A profile is the session snapshot wrapped in the machine/user bound
//! protection of the OS (Windows DPAPI in the real app), prefixed with a magic marker:
//!
//! * `ETM0` (profile version 4, the only one this app reads): `ETM0 | snapshot`, then DPAPI.
//!   It is byte-compatible with the password-free profiles of the Electron version.
//!
//! Profiles written by older versions (v1-v3) were additionally locked with a password.
//! They cannot be opened any more; the user signs in to the account and saves it again.

use crate::error::{Error, Result};

const MAGIC_OPEN: &[u8; 4] = b"ETM0";

/// Machine/user bound wrapping layer (Windows DPAPI in the real app).
pub trait Protector {
    fn protect(&self, data: &[u8]) -> Result<Vec<u8>>;
    fn unprotect(&self, data: &[u8]) -> Result<Vec<u8>>;
}

pub fn encrypt_open(p: &dyn Protector, plain: &str) -> Result<String> {
    let mut raw = MAGIC_OPEN.to_vec();
    raw.extend_from_slice(plain.as_bytes());
    Ok(hex(&p.protect(&raw)?))
}

pub fn decrypt_open(p: &dyn Protector, enc_hex: &str) -> Result<String> {
    let raw = p.unprotect(&unhex(enc_hex)?)?;
    if raw.len() < 4 || &raw[..4] != MAGIC_OPEN {
        return Err(Error::app("profile_corrupted", "Corrupted profile."));
    }
    String::from_utf8(raw[4..].to_vec()).map_err(|_| Error::app("profile_corrupted", "Corrupted profile."))
}

pub fn hex(data: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(data.len() * 2);
    for b in data {
        s.push(DIGITS[(b >> 4) as usize] as char);
        s.push(DIGITS[(b & 15) as usize] as char);
    }
    s
}

pub fn unhex(s: &str) -> Result<Vec<u8>> {
    let bytes = s.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err(Error::app("profile_corrupted", "Corrupted profile."));
    }
    let nib = |c: u8| -> Result<u8> {
        match c {
            b'0'..=b'9' => Ok(c - b'0'),
            b'a'..=b'f' => Ok(c - b'a' + 10),
            b'A'..=b'F' => Ok(c - b'A' + 10),
            _ => Err(Error::app("profile_corrupted", "Corrupted profile.")),
        }
    };
    bytes.chunks(2).map(|p| Ok(nib(p[0])? << 4 | nib(p[1])?)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stand-in for DPAPI in tests: reversible, but visibly different from the input.
    pub struct XorProtector;
    impl Protector for XorProtector {
        fn protect(&self, d: &[u8]) -> Result<Vec<u8>> {
            Ok(d.iter().map(|b| b ^ 0x5a).collect())
        }
        fn unprotect(&self, d: &[u8]) -> Result<Vec<u8>> {
            self.protect(d)
        }
    }

    #[test]
    fn open_roundtrip_goes_through_the_protector() {
        let p = XorProtector;
        let e = encrypt_open(&p, "hello").unwrap();
        assert_eq!(decrypt_open(&p, &e).unwrap(), "hello");
        assert!(!e.contains(&hex(b"hello")), "the plaintext must not appear in the stored form");
    }

    #[test]
    fn open_rejects_data_without_the_marker() {
        let p = XorProtector;
        // Short data, other formats (the old password-protected `ETM2`) and plain text.
        for raw in [&b""[..], &b"ETM"[..], &b"ETM2xxxx"[..], &b"nothing"[..]] {
            let stored = hex(&p.protect(raw).unwrap());
            let err = decrypt_open(&p, &stored).unwrap_err();
            assert_eq!(err.code(), "profile_corrupted", "{raw:?}");
        }
    }

    #[test]
    fn hex_roundtrip() {
        assert_eq!(unhex(&hex(&[0, 1, 254, 255])).unwrap(), vec![0, 1, 254, 255]);
        assert!(unhex("abc").is_err());
        assert!(unhex("zz").is_err());
    }
}
