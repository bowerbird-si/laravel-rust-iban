//! IBAN validation and formatting for Laravel for Rust.
//!
//! ```
//! use laravel_rust_iban::{Iban, IbanRule};
//!
//! let iban = Iban::parse("be68 5390 0754 7034")?;
//! assert_eq!(iban.human_format(), "BE68 5390 0754 7034");
//! let rule = IbanRule::new().countries(["BE"]).national_check_digits();
//! # let _ = rule;
//! # Ok::<(), laravel_rust_iban::Error>(())
//! ```

use laravel::{
    foundation::ServiceProvider,
    validation::{Field, Rule, RuleError, ValidationRule},
};

pub use laravel_rust_iban_core::*;

/// The default Laravel validation message for an IBAN rule.
pub const DEFAULT_MESSAGE: &str = "The :attribute must be a valid IBAN.";

/// A Laravel validation rule for IBAN strings. PHP: `verify_iban()`.
///
/// The options are cumulative. Laravel treats blank values as absent and skips
/// this rule for them. Add `required` for mandatory fields. To limit stored raw input,
/// check its byte length with `str::len` before storing it, including for blank strings.
/// The parser caps raw input at 1024 bytes.
///
/// ```
/// use laravel_rust_iban::IbanRule;
/// let rule = IbanRule::new().strict().countries(["BE", "NL"]).sepa_only();
/// # let _ = rule;
/// ```
#[derive(Clone, Debug)]
pub struct IbanRule {
    strict: bool,
    countries: Option<Vec<String>>,
    sepa: bool,
    eu: bool,
    national: bool,
    message: String,
}

impl Default for IbanRule {
    fn default() -> Self {
        Self::new()
    }
}

impl IbanRule {
    /// Accepts any registered country in lenient format. PHP: `verify_iban()`.
    pub fn new() -> Self {
        Self {
            strict: false,
            countries: None,
            sepa: false,
            eu: false,
            national: false,
            message: DEFAULT_MESSAGE.to_owned(),
        }
    }

    /// Requires uppercase electronic format. PHP: `verify_iban($iban, true)`.
    #[must_use]
    pub fn strict(mut self) -> Self {
        self.strict = true;
        self
    }

    /// Restricts the rule to the given prefixes, ignoring ASCII case.
    /// PHP: combine `verify_iban()` with `iban_get_country_part()`.
    #[must_use]
    pub fn countries(mut self, prefixes: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.countries = Some(
            prefixes
                .into_iter()
                .map(|prefix| prefix.as_ref().to_ascii_uppercase())
                .collect(),
        );
        self
    }

    /// Requires a SEPA prefix. PHP: `iban_country_is_sepa()`.
    #[must_use]
    pub fn sepa_only(mut self) -> Self {
        self.sepa = true;
        self
    }

    /// Requires an EU member prefix. PHP: `iban_country_get_is_eu_member()`.
    #[must_use]
    pub fn eu_only(mut self) -> Self {
        self.eu = true;
        self
    }

    /// Requires a passing national check and rejects accounts without one.
    /// PHP: `iban_verify_nationalchecksum()`.
    #[must_use]
    pub fn national_check_digits(mut self) -> Self {
        self.national = true;
        self
    }

    /// Sets the Laravel message template. The framework expands `:attribute`.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    fn accepts(&self, value: &str) -> bool {
        let parsed = if self.strict {
            Iban::parse_strict(value)
        } else {
            Iban::parse(value)
        };
        let Ok(iban) = parsed else { return false };
        let country = iban.country();
        self.countries
            .as_ref()
            .is_none_or(|prefixes| prefixes.iter().any(|prefix| prefix == country.code()))
            && (!self.sepa || country.is_sepa())
            && (!self.eu || country.is_eu_member())
            && (!self.national || iban.national_check() == NationalCheck::Valid)
    }
}

impl ValidationRule for IbanRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        if field.value.is_none_or(|value| {
            value.is_null()
                || value
                    .as_str()
                    .is_some_and(|text| text.is_empty() || self.accepts(text))
        }) {
            Ok(())
        } else {
            Err(field.reject(self.message.as_str()))
        }
    }
}

impl From<IbanRule> for Rule {
    fn from(rule: IbanRule) -> Self {
        Self::custom(rule)
    }
}

/// Registers the IBAN template filters when the `minijinja` feature is enabled.
///
/// ```
/// let provider = laravel_rust_iban::IbanServiceProvider;
/// # let _ = provider;
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct IbanServiceProvider;

impl ServiceProvider for IbanServiceProvider {
    #[cfg(feature = "minijinja")]
    fn register(&self, app: &mut laravel::container::Registrar) {
        use laravel::view::minijinja::Value;

        app.views().minijinja(|env| {
            env.add_filter("iban_human", |value: Value| {
                parse_template_input(&value)
                    .map(|iban| iban.human_format())
                    .unwrap_or_default()
            });
            env.add_filter("iban_machine", |value: Value| {
                parse_template_input(&value)
                    .map(|iban| iban.to_string())
                    .unwrap_or_default()
            });
            env.add_filter("iban_obfuscated", |value: Value| {
                parse_template_input(&value)
                    .map(|iban| iban.obfuscated_format())
                    .unwrap_or_default()
            });
            env.add_filter("iban_valid", |value: Value| {
                parse_template_input(&value).is_some()
            });
        });
    }
}

#[cfg(feature = "minijinja")]
fn parse_template_input(value: &laravel::view::minijinja::Value) -> Option<Iban> {
    use laravel::view::minijinja::value::ValueKind;

    if value.kind() != ValueKind::String {
        return None;
    }
    Iban::parse(value.as_str()?).ok()
}

/// Returns the version of the Laravel adapter.
///
/// ```
/// assert!(!laravel_rust_iban::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(all(test, feature = "minijinja"))]
mod tests {
    use laravel::view::minijinja::Value;

    #[test]
    fn template_byte_strings_are_rejected() {
        let bytes = Value::from_bytes(b"BE68539007547034".to_vec());
        assert!(super::parse_template_input(&bytes).is_none());
    }
}
