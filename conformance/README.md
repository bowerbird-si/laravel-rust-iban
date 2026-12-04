# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case in `cases/` through
`globalcitizen/php-iban` (`v5.03b`, `LGPL-3.0-only`) via its public API only and writes the
observed outputs to `fixtures/`. Both `laravel-rust-iban` (fixture owner) and `laravel-go-iban`
(follower via `scripts/kit parity sync`) test against these fixtures.

```text
conformance/
├── cases/       inputs, one case per call or scenario, each with a stable id and ability id
├── php/         the Composer project that pins globalcitizen/php-iban v5.03b
├── fixtures/    PHP's observed output, generated and committed, with provenance (format_version 1)
└── generate.sh  the regeneration command named in parity.toml
```

## Fixture count rule

`[fixtures] count` in `parity.toml` is the total number of case entries summed across all group
JSON files in `conformance/fixtures/` (equal to `total_cases` in `conformance/fixtures/manifest.json`).

## Independent implementation boundary

`conformance/php/generate.php` calls only `globalcitizen/php-iban`'s public API as a black box.
The country pattern cases record whether the pattern matches synthetic input. The example cases
record presence, byte length or strict validity.
Implementers MUST NOT inspect `conformance/php/vendor/` or upstream PHP source.

## Regenerate and check

Regenerate in the pinned Docker image (`[environment] image` in `parity.toml`), then verify zero diff:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if committed fixtures differ from what PHP generates
```

Never edit a fixture by hand. See `design/SPEC.md` and the `php-parity` skill.

## Add a case

1. Add the case to its group file in `cases/` with a unique `id`, its `ability` id, the `op` and the `input`.
2. Regenerate the fixtures and set `[fixtures] count` in `parity.toml` to the manifest's `total_cases`.
3. Commit the case, the fixtures and `parity.toml` together.

A `notes` field says what the case shows. Describe observed behaviour and the public rule it is
compared with; never describe the PHP package's internals.

## Hosts whose containers cannot resolve names

`scripts/kit parity regenerate` runs the image on Docker's default bridge network. On a host where
that network cannot resolve public names, run the same commands with host networking and hand the
files back to your user:

```sh
docker run --rm --network host -v "$PWD:/work" -w /work -e COMPOSER_ALLOW_SUPERUSER=1 \
  --entrypoint sh "$(grep '^image' parity.toml | cut -d'"' -f2)" \
  -c 'install-php-extensions @composer >/dev/null && conformance/generate.sh; rc=$?; chown -R '"$(id -u):$(id -g)"' /work/conformance; exit $rc'
```

The result is the same; the pinned image and the lock file decide the output.
