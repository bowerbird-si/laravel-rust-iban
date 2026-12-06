# laravel-rust-iban

IBAN validation, formatting, national checksums, and country registry data for Rust and Laravel for Rust.

Rust port of [`globalcitizen/php-iban`](https://github.com/globalcitizen/php-iban).

```rust
use laravel_rust_iban::Iban;

fn main() -> Result<(), laravel_rust_iban::Error> {
    let iban = Iban::parse("be68 5390 0754 7034")?;
    assert_eq!(iban.machine_format(), "BE68539007547034");
    assert_eq!(iban.human_format(), "BE68 5390 0754 7034");
    assert_eq!(iban.obfuscated_format(), "BE** **** **** 7034");
    Ok(())
}
```

The package has two crates:

| Crate | What it holds |
| --- | --- |
| `laravel-rust-iban-core` | The framework-free library: `Iban`, `Country`, `NationalCheck`, `Error` and the free functions. No runtime dependencies. |
| `laravel-rust-iban` | The Laravel for Rust adapter: re-exports the core, and adds the `IbanRule` validation rule and the `IbanServiceProvider` with optional MiniJinja filters. |

The package does not port BIC handling: `globalcitizen/php-iban` has none.

## Start

| If you want to… | Read |
| --- | --- |
| Install the package and validate your first IBAN | [Getting started](getting-started.md) |

## Guides

| If you want to… | Read |
| --- | --- |
| Parse, format and split IBANs, and work with check digits | [Working with IBANs](ibans.md) |
| Check Belgian, Spanish, French and other national check digits | [National check digits](national-check-digits.md) |
| Look up a country's IBAN length, structure, SEPA status and EU membership | [Countries](countries.md) |
| Validate request input and format IBANs in templates | [Validation and templates](validation.md) |

## Cookbook

| If you want to… | Read |
| --- | --- |
| Copy tested recipes for storing IBANs, inspecting banks, Laravel rules, payout files and error handling | [Cookbook](cookbook.md) |

## Reference

| If you want to… | Read |
| --- | --- |
| Look up every error variant, the order of checks and common validation problems | [Troubleshooting](troubleshooting.md) |

## Migrating

| If you want to… | Read |
| --- | --- |
| Find the Rust equivalent of a PHP call | [Migrating from PHP](migrating-from-php.md) |

Community package, not affiliated with Laravel.
