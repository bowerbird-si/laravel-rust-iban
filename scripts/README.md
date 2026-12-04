# Registry generation

Run `python3 scripts/generate-registry.py` from the package checkout after updating
the independently transcribed facts in `design/countries.json`. Use `--check`
to confirm that the generated Rust source matches its inputs.

The structural table records SWIFT IBAN Registry Release 103 (September 2026).
Its row sources point to the relevant PDF pages. The generator records the
SHA-256 of the structural JSON alongside the release and source URL.

When a maintainer downloads the Release 103 TXT in a browser, record the download
date and SHA-256 of the exact bytes and use that file to cross-check the
transcribed rows. Keep the TXT and PDF outside the repository.
