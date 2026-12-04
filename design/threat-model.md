# IBAN input threat model

Form fields, pasted text and template values are untrusted. Parsing and check digit
operations inspect at most 1024 raw bytes and accept electronic IBANs up to 34
characters. The parser enforces the registered length and BBAN classes before
applying MOD 97-10. Its arithmetic uses bounded remainders without a big integer,
a runtime regular expression, or an external service.

A valid IBAN is a structurally valid account identifier. Its validity does not
establish ownership, account existence or authorization to pay. National checks
are separate from international check digits. Unsupported national algorithms
are rejected when the application opts into national checking.

Errors and Laravel messages omit the submitted account number. Debug output for
a parsed IBAN masks its middle and part extraction identifies only the country
in debug output. Display and electronic formatting return the
full account identifier and are intended for callers that need it. Suggestion
generation returns full, checksum-valid candidates. Applications must let users
confirm the intended IBAN before using a suggestion in a payment.

The registry is immutable at runtime. Country-data tests verify every row and
the two fuzz targets exercise arbitrary input, including invalid UTF-8 converted
to replacement characters before it reaches the string API.
