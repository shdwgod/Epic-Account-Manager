use serde_json::{json, Value};
use std::fmt;

/// Errors surfaced to the UI.
///
/// `code` is a stable identifier the frontend translates (`errors.*` in
/// `ui/locales/`); `message` is the English fallback used by logs, tests and
/// by any client that does not know the code yet.
#[derive(Debug, Clone)]
pub struct Error {
    code: &'static str,
    message: String,
    detail: Option<String>,
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn app(code: &'static str, msg: impl Into<String>) -> Self {
        Error { code, message: msg.into(), detail: None }
    }

    /// Like [`Error::app`], plus a runtime detail (an OS error message) that the
    /// UI interpolates as `{detail}` in the translated text.
    pub fn app_detail(code: &'static str, msg: impl Into<String>, detail: impl Into<String>) -> Self {
        Error { code, message: msg.into(), detail: Some(detail.into()) }
    }

    pub fn unexpected(msg: impl Into<String>) -> Self {
        Error { code: "unexpected", message: format!("Unexpected error: {}", msg.into()), detail: None }
    }

    pub fn wrong_password() -> Self {
        Error::app("wrong_password", "Wrong password.")
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    /// English text, shown when the UI has no translation for `code`.
    pub fn message(&self) -> String {
        self.message.clone()
    }

    /// The `error` payload of a failed envelope: `{ "code": ..., "message": ... }`.
    pub fn to_value(&self) -> Value {
        let mut value = json!({ "code": self.code, "message": self.message });
        if let Some(detail) = &self.detail {
            value["detail"] = Value::String(detail.clone());
        }
        value
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

macro_rules! unexpected_from {
    ($($t:ty),* $(,)?) => {$(
        impl From<$t> for Error {
            fn from(e: $t) -> Self { Error::unexpected(e.to_string()) }
        }
    )*};
}

unexpected_from!(std::io::Error, serde_json::Error, base64::DecodeError, std::string::FromUtf8Error);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_errors_carry_a_code_and_an_english_fallback() {
        let error = Error::app("name_required", "Enter a name.");
        assert_eq!(
            error.to_value(),
            json!({ "code": "name_required", "message": "Enter a name." }),
            "the UI translates `code` and falls back to `message`"
        );
    }

    #[test]
    fn details_travel_with_the_error_so_the_ui_can_interpolate_them() {
        let error = Error::app_detail("launcher_start_failed", "Could not start: denied", "denied");
        assert_eq!(error.to_value()["detail"], json!("denied"));
        assert_eq!(error.message(), "Could not start: denied");
    }

    #[test]
    fn unexpected_errors_keep_the_old_prefix_and_their_code_is_not_translatable() {
        let error = Error::unexpected("boom");
        assert_eq!(error.code(), "unexpected");
        assert_eq!(error.message(), "Unexpected error: boom");
    }
}
