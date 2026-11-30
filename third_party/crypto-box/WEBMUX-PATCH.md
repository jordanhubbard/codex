# Private crypto-box backend fork

This directory retains the Rust source, tests and licenses from the verified
`crypto_box` 0.9.1 crates.io archive. `WEBMUX-PROVENANCE.json` records the archive
checksum and every unchanged upstream file checksum.

The normalized Cargo manifest changes the curve25519-dalek backend requirement
from 4 to 5.1.0 to address RUSTSEC-2026-0620. Because upstream exposes its backend
`Scalar` type, this is explicitly a private **major** fork,
`1.0.0-webmux.1`, consumed through a direct path dependency. It is not claimed
to be a semver-compatible upstream 0.9 patch or an upstream published version.
Public backend types change to curve25519-dalek 5. Native callers must be
compiled and qualified against that change.

No cryptographic algorithm, wire format, randomness source, key conversion,
serialization implementation or test assertion is changed. The original
all-feature upstream tests, including encryption/decryption, sealed boxes,
Edwards/Montgomery conversion and serialization, are retained. Passing those
tests alone does not establish full consumer, platform or release acceptance.

Keep the existing security/license/source policy intact. Remove this fork when
a reviewed upstream release supports the patched backend and its full native
consumer graph and interoperability controls have passed.

Tracked by https://github.com/jordanhubbard/webmux/issues/845.
