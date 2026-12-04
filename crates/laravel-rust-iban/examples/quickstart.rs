//! Parse and format a Belgian IBAN and configure a Laravel rule.

use laravel_rust_iban::{Iban, IbanRule, NationalCheck};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let iban = Iban::parse("be68 5390 0754 7034")?;
    assert_eq!(iban.human_format(), "BE68 5390 0754 7034");
    assert_eq!(iban.national_check(), NationalCheck::Valid);

    let _rule = IbanRule::new().countries(["BE"]).national_check_digits();
    Ok(())
}
