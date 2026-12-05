# Downstream native preview version

This branch prepares the unreleased WebMux fork preview
`0.174.0-alpha.1.20261205`. It is not an official OpenAI artifact, a stable
release, or permission to activate an installed runtime.

The version follows an actual upstream source baseline. Upstream release
`rust-v0.174.0-alpha.1` is commit
`a34649973c88cd3f0636d488657a8d7490fbae6a`, whose parent is
`98f8a3311ba7cac785e570713127e9127af4043a`. Its only change is the workspace
version in `codex-rs/Cargo.toml`, from `0.0.0` to `0.174.0-alpha.1`.

The preceding downstream source
`cdf75ab609e0a82fad4b6622dbcd746349f63672` contains that upstream parent through
its merge ancestry. The complete hosted graph reports 91 commits ahead of the
parent and one missing release commit. The newer comparison reference
`6aaf2a86b198bb0ee8f9d995e79155ad5c7f6357` is also an ancestor, with 85
downstream commits beyond it. A raw-object traversal independently verifies the
parent path despite the local repository's shallow boundary; a first-parent-only
walk cannot establish this merge ancestry.

The additional numeric prerelease component identifies this downstream preview
by build date. It fits the existing release validator and package semantic
version parser and avoids reusing or moving the upstream release tag. No tag or
release is created by this change. Any future package must bind its actual fork
commit, inputs, target/ABI and hashes; upstream ancestry is not official-binary
provenance.

The workspace version is the canonical source used by native crate version
metadata and the package builder. Models-manager derives its client version from
the compiled Cargo version. A development `0.0.0` executable is not evidence of
the named preview's catalog or package behavior. Do not override runtime
versions/originators, copy a model cache, or replace installed binaries to obtain
catalog parity.

The lockfile records the same preview version for all 181 local packages that
inherit the workspace version. Their dependency lists and all external package
versions, sources and checksums remain unchanged. Bazel reads these versions
during dependency analysis; leaving the old local versions prevents that analysis
from completing. The upstream release workflow likewise refreshes workspace
versions before its Bazel helper build.

## Composition with the retained native fixes

The combined candidate merges preview source
`2c3a23153f58f5e64179e80c05d0d703e368ead6` into native fix/diagnostic source
`fcf96f5d450dd756fe8a89cdd98da66b41234d0e` (draft native PR #30). The latter
already includes the explicit curve-backend compatibility forks from PR #27,
notification deadline repair from #28, watch-registration repair from #29, and
the original web-search deprecation phase diagnostics. The normal Git merge
has no conflicts. Against that base, the Cargo workspace changes only its
version, and the lock changes only the same 181 inherited local versions. All
external dependency fields, runtime/test source, audit policy and Bazel lock
data remain equal to that base; curve25519-dalek remains solely 5.1.0.

The earlier AMD64 catalog/real-request results and ARM64 release cross-build,
canonical package factories and native gzip/zstd smoke results belong to
`2c3a2315`. They do not qualify this combined candidate. Retain those artifacts
and every earlier failure separately. The combined source still requires the
original audit, Clippy, full native platform/target inventory and package/model
qualification, followed by review and normal integration. The original #881
GNU timeout and other platform failures remain open. Version composition does
not repair those failures or authorize activation, signing or publication.

Before this preview can qualify, build the complete canonical package and verify
its actual entrypoint/helpers, version, platform and file hashes. Retain the
original source-bound `0.0.0` control and compare independently fresh profiles
with matched configuration, legitimate WebMux client identity and the original
auth file referenced in place. Preserve original auth/config and protected
process identities, bounded RPC/cleanup, and zero thread/turn/coding/inference
requests for catalog observation. A later catalog pass must not erase the
earlier missing-model failures or imply complete provider/actor continuity.

Historical Windows core-target evidence at `cdf75ab` retains that exact source;
it is not a Windows result for this changed preview. Existing sandbox deletion,
cloud-config, approved-Git, wider platform, signing and full release acceptance
remain required. Windows dispatch holds remain in force. No installed activation
or hosted native qualification is authorized by this document.

Tracked by [WebMux #761](https://github.com/jordanhubbard/webmux/issues/761) and
[the full release objective](https://github.com/jordanhubbard/webmux/issues/816).
