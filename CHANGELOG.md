# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.0] - 2026-12-05

The Laravel adapter requires Laravel for Rust 0.2. The core crate has no runtime dependencies.

### Added

- Framework-free IBAN parsing, electronic and paper formatting, account masking, international
  and national check digits, and look-alike suggestions.
- Validation and country queries for the 89 SWIFT Release 103 prefixes.
- A Laravel for Rust 0.2 validation rule with country, SEPA, EU and national check options.
- Optional MiniJinja filters for formatting and validation.
