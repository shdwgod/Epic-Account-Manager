//! Compatibility with password-free profiles written by the old Electron app.
//!
//! `tests/fixtures/node_vectors.json` was produced by running the *original* crypto
//! code from `main.js` (with DPAPI swapped for the identity function, since DPAPI is
//! supplied by Windows in both versions). If this passes, password-free profiles saved by
//! `Epic.Account.Manager.1.0.0.exe` can be opened by this version. Profiles that were
//! locked with a password are not supported any more.

use eam::crypto::{self, Protector};
use eam::error::Result;
use serde_json::Value;

struct Identity;
impl Protector for Identity {
    fn protect(&self, d: &[u8]) -> Result<Vec<u8>> {
        Ok(d.to_vec())
    }
    fn unprotect(&self, d: &[u8]) -> Result<Vec<u8>> {
        Ok(d.to_vec())
    }
}

fn vectors() -> Value {
    serde_json::from_str(include_str!("fixtures/node_vectors.json")).unwrap()
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_else(|| panic!("missing {k}"))
}

#[test]
fn rust_opens_node_password_free_profiles() {
    let v = vectors();
    assert_eq!(crypto::decrypt_open(&Identity, s(&v, "etm0_hex")).unwrap(), s(&v, "snapshot"));
}

/// Reverse direction: Rust writes, the original Node code reads. Run with
/// `EAM_RUST_VECTORS_OUT=<file> cargo test --test node_compat` and check it with
/// the original `decryptOpen` from main.js.
#[test]
fn emit_vectors_for_node() {
    let Some(out) = std::env::var_os("EAM_RUST_VECTORS_OUT") else { return };
    let v = vectors();
    let doc = serde_json::json!({
        "snapshot": s(&v, "snapshot"),
        "etm0_hex": crypto::encrypt_open(&Identity, s(&v, "snapshot")).unwrap(),
    });
    std::fs::write(out, serde_json::to_string_pretty(&doc).unwrap()).unwrap();
}
