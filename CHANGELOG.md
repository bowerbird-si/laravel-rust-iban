# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.5.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.4

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-iban = "0.4"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-iban = "0.5"
```

If you use only `laravel-rust-iban-core`, update it to `"0.5"`. The core crate remains independent of Laravel.

## [0.4.0] - 2026-12-22

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The README's status line and the docs site's install command name the current version.

### Migration from 0.3

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-iban = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-iban = "0.4"
```

If you use only `laravel-rust-iban-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-iban = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-iban = "0.3"
```

If you use only `laravel-rust-iban-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-11

Requires `laravel-rust` 0.3 (was 0.2).

### Changed

- **Breaking:** requires `laravel-rust` 0.3 (was 0.2).

### Migration from 0.1

Update both dependencies in `Cargo.toml`.

Before

```toml
[dependencies]
laravel-rust = "0.2"
laravel-rust-iban = "0.1"
```

After

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-iban = "0.2"
```

If you use the standalone `laravel-rust-iban-core` crate, bump it to 0.2. It still does not require the framework.

## [0.1.0] - 2026-12-05

The Laravel adapter requires Laravel for Rust 0.2. The core crate has no runtime dependencies.

### Added

- Framework-free IBAN parsing, electronic and paper formatting, account masking, international
  and national check digits, and look-alike suggestions.
- Validation and country queries for the 89 SWIFT Release 103 prefixes.
- A Laravel for Rust 0.2 validation rule with country, SEPA, EU and national check options.
- Optional MiniJinja filters for formatting and validation.
