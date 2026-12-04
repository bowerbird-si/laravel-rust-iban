# Rust value type and Laravel rule

`Iban` owns the electronic representation and is constructed by successful international
validation. Its methods operate on that value, and borrowing a part does not allocate.
The raw helper functions handle pasted strings and operations such as check digit repair, which
need to work before the check digits are correct.

The Laravel adapter re-exports the entire core library and calls its rule `IbanRule` so both types
can be imported together. The rule performs international validation first and applies its optional
country and national conditions to the verified value. Each condition must pass for the rule to
accept the field.

Errors and the national check verdict are typed and non-exhaustive. National verification is a
separate operation from international validation. The raw repair helper updates national check
digits and then computes the international pair from the corrected BBAN.
