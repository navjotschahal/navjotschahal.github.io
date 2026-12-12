//! Field-level validation, in the spirit of Bean Validation: collect every
//! violation, then fail once with the full list.

use crate::error::{DomainError, DomainResult};

pub const MAX_TITLE: usize = 300;
pub const MAX_SHORT_TEXT: usize = 500;
pub const MAX_LONG_TEXT: usize = 20_000;
pub const MAX_URL: usize = 2_048;
pub const MAX_LIST_ITEMS: usize = 100;
pub const MAX_LIST_ITEM: usize = 2_000;
pub const MIN_YEAR: i32 = 1900;
pub const MAX_YEAR: i32 = 2200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

impl FieldError {
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

/// Accumulates [`FieldError`]s. Finish with [`Validator::finish`].
#[derive(Debug, Default)]
pub struct Validator {
    errors: Vec<FieldError>,
}

impl Validator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fail(&mut self, field: &str, message: impl Into<String>) -> &mut Self {
        self.errors.push(FieldError::new(field, message));
        self
    }

    pub fn check(&mut self, ok: bool, field: &str, message: &str) -> &mut Self {
        if !ok {
            self.fail(field, message);
        }
        self
    }

    /// Non-blank, at most `max` characters.
    pub fn required(&mut self, field: &str, value: &str, max: usize) -> &mut Self {
        if value.trim().is_empty() {
            self.fail(field, "must not be blank");
        } else {
            self.max_len(field, value, max);
        }
        self
    }

    pub fn max_len(&mut self, field: &str, value: &str, max: usize) -> &mut Self {
        if value.chars().count() > max {
            self.fail(field, format!("must be at most {max} characters"));
        }
        self
    }

    pub fn optional(&mut self, field: &str, value: Option<&str>, max: usize) -> &mut Self {
        if let Some(value) = value {
            self.required(field, value, max);
        }
        self
    }

    pub fn year(&mut self, field: &str, year: i32) -> &mut Self {
        self.check(
            (MIN_YEAR..=MAX_YEAR).contains(&year),
            field,
            "must be a year between 1900 and 2200",
        )
    }

    pub fn list(&mut self, field: &str, items: &[String]) -> &mut Self {
        if items.len() > MAX_LIST_ITEMS {
            self.fail(field, format!("must have at most {MAX_LIST_ITEMS} items"));
        }
        for (i, item) in items.iter().enumerate() {
            self.required(&format!("{field}[{i}]"), item, MAX_LIST_ITEM);
        }
        self
    }

    /// A link the frontend will render: an absolute http(s)/mailto URL or a
    /// relative media path. Anything else (e.g. `javascript:`) is rejected.
    pub fn link(&mut self, field: &str, value: &str) -> &mut Self {
        self.required(field, value, MAX_URL);
        if !is_safe_link(value) {
            self.fail(
                field,
                "must be an http(s) or mailto URL, or a relative media path",
            );
        }
        self
    }

    pub fn optional_link(&mut self, field: &str, value: Option<&str>) -> &mut Self {
        if let Some(value) = value {
            self.link(field, value);
        }
        self
    }

    /// An absolute http(s) URL only.
    pub fn absolute_url(&mut self, field: &str, value: &str) -> &mut Self {
        self.required(field, value, MAX_URL);
        if !(value.starts_with("https://") || value.starts_with("http://")) {
            self.fail(field, "must be an absolute http(s) URL");
        }
        self
    }

    pub fn finish(&mut self) -> DomainResult<()> {
        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(DomainError::Validation(std::mem::take(&mut self.errors)))
        }
    }
}

fn is_safe_link(value: &str) -> bool {
    let lower = value.trim().to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") || lower.starts_with("mailto:")
    {
        return true;
    }
    // Relative path: no scheme, not protocol-relative, no control characters.
    !lower.contains(':')
        && !lower.starts_with("//")
        && !lower.contains('\\')
        && !value.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_absolute_and_relative_links() {
        for ok in [
            "https://github.com/x",
            "http://example.com",
            "mailto:a@b.c",
            "assets/media/x.png",
            "quantum/bloch.mp4",
        ] {
            assert!(is_safe_link(ok), "{ok}");
        }
    }

    #[test]
    fn rejects_script_and_protocol_relative_links() {
        for bad in [
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            "data:text/html,x",
            "//evil.example",
            "a\\b",
            "a\nb",
        ] {
            assert!(!is_safe_link(bad), "{bad}");
        }
    }

    #[test]
    fn collects_all_errors() {
        let mut v = Validator::new();
        v.required("title", " ", 10).year("year", 1700).link("url", "ftp://x");
        match v.finish() {
            Err(DomainError::Validation(errors)) => assert_eq!(errors.len(), 3),
            other => panic!("expected validation error, got {other:?}"),
        }
    }

    #[test]
    fn max_len_counts_characters_not_bytes() {
        let mut v = Validator::new();
        v.max_len("name", "ééé", 3);
        assert!(v.finish().is_ok());
    }
}
