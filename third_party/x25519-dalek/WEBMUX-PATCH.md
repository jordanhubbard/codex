# x25519-dalek 2 backend compatibility patch

This directory retains every Rust source, test and license byte from the
verified `x25519-dalek` 2.0.1 crates.io archive. The normalized Cargo manifest's
curve25519-dalek requirement changes from 4 to 5.1.0 to address
RUSTSEC-2026-0620. `WEBMUX-PROVENANCE.json` records the original archive and
unchanged file checksums, plus both manifest checksums.

The wrapper's public byte-oriented keys and rand_core 0.6 API are retained so
age, clatter and rtc-dtls can use the patched curve implementation without
unrelated consumer API migrations. The underlying Montgomery point fields are
private. No cryptographic algorithm, clamping, key format, randomness source,
serialization implementation or test assertion is modified.

The original upstream all-feature tests and RFC7748 vectors are retained,
including their existing explicit ignored cases. Those tests do not replace
full consumer, feature, security audit, platform or release qualification.
Keep the existing audit policy intact; no advisory suppression is introduced.
Replace the compatibility patch when the consumer graph supports a reviewed
upstream patched-backend release and all required acceptance passes.

Tracked by https://github.com/jordanhubbard/webmux/issues/845.
