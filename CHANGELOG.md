# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [5.0.1] - 2026-12-30

### Security

- X4: the CI toolchains are pinned explicitly. The MSRV job states
  `toolchain: 1.99.1` on the action snapshot, runs `cargo +1.99.1
  check`, and prints `rustc +1.99.1 --version`; the fuzz job states
  `toolchain: nightly`.
- XC-16: the audit workflow adds the license gate, running `cargo deny
  check advisories bans licenses sources` on the weekly cron.
- XC-15: the manifest lints forbid `unsafe` code
  (`unsafe_code = "forbid"`).
- XC-11: SECURITY.md documents the CI trust model: the self-hosted
  runners execute code from branches of this repository, forked pull
  requests do not run, and the maintainers accept this risk.

## [5.0.0] - 2026-12-24

### Security

No multi-codec behavior changed in this release except through the
`multi-trait` 2.0.0 migration. The sealed VBARE envelope, the serde
forms, the codec table, and the varint wire form are unchanged.

- The `multi-trait` dependency moved from 1.1 to 2.0.0. multi-trait 2
  carries MT-01 (the bool wire rule accepts only the canonical 0 and 1)
  and XC-03 (the varuint 9-octet maximum is enforced on every decode
  path) from the Tier 0 release. For this crate the varint cap
  tightens the accepted inputs of `Codec` varint parses; the codec
  table itself is unchanged.
- XC-01: every CI job on the self-hosted runners now carries the
  fork-PR guard, so a forked pull request never executes code on the
  self-hosted pool.
- XC-02: every workflow runs under a top-level
  `permissions: contents: read`, every `uses:` is pinned to a full
  commit SHA, and Dependabot watches the `github-actions` ecosystem so
  the pins stay current.
- XC-04, XC-10: CI installs `cargo-audit --locked --version 0.23.0`
  instead of the first cached binary it finds, and the new committed
  `deny.toml` gates the lock file on every run
  (`cargo deny check advisories bans sources`). The lock file stands
  clean: no yanked pin, no open advisory.
- XC-07: the audit runs on a weekly schedule even with no pushes
  (`.github/workflows/audit.yml`) instead of only after builds.
- XC-06: the new `fuzz/` crate carries the `codec_try_from`
  (`TryFrom<&[u8]>`) and `codec_open` (the sealed VBARE envelope)
  targets, linted and smoked on the CI schedule
  (`.github/workflows/fuzz.yml`, 60 s per target on the macOS runner)
  instead of relying on the local fuzz sessions alone.
- XC-05: `SECURITY.md` dropped the false `ensure_no_std` CI claim and
  the stale `version = "1.1"` dependency examples; the supported
  versions are now 5.0.x.

## [4.2.1] - 2026-12-23

### Fixed

- The descriptions of the two private-key rows `mlkem-768-priv` 0x1314 and `mlkem-1024-priv` 0x1315 said "public key"; they now say "private key", like every other `*-priv` row of `table.csv`. The codes, names, and statuses of the rows did not change.

## [4.2.0] - 2026-12-22

### Added

- Ten draft multicodec rows for the Lamport and Lamport-Merkle keys and signatures over BLAKE3-512: `lamport-blake3-512-pub` 0x1a1f, `lamport-blake3-512-priv` 0x1a2f, `lamport-blake3-512-priv-share` 0x1a3f, `lamport-blake3-512-sig` 0x1a4f, `lamport-blake3-512-sig-share` 0x1a5f, `lamport-merkle-blake3-512-pub` 0x1a6f, `lamport-merkle-blake3-512-priv` 0x1a7f, `lamport-merkle-blake3-512-priv-share` 0x1a8f, `lamport-merkle-blake3-512-sig` 0x1a9f, and `lamport-merkle-blake3-512-sig-share` 0x1aaf. Each row sits after its BLAKE3-256 counterpart in `table.csv`.
- The test `lamport_blake3_512_rows_decode_from_their_code_and_name` in `table_tag_tests.rs` pins each new code, name, and tag.

### Fixed

- The row-count pin of `each_table_code_seals_to_its_varint_bytes` in `tests/vbare_tests.rs` lagged the 4.1.0 rows at 902, so the both-forms build failed the test.

## [4.1.0] - 2026-12-20

### Added

- Eleven draft multicodec rows with the `serialization` tag for the attribute payload types of `multi-sig` and `multi-key` and for the lock binding of `provenance-log`: `threshold-metadata` 0xd04030, `threshold-meta-cipher` 0xd04031, `threshold-disclosure` 0xd04032, `bls12_381-sig-threshold-data` 0xd04033, `threshold-participant` 0xd04034, `threshold-participants` 0xd04035, `keysplit-scheme` 0xd04036, `keysplit-dual-payload` 0xd04037, `keysplit-share-payload` 0xd04038, `bls12_381-key-threshold-data` 0xd04039, and `provenance-log-lock-binding` 0xd04040.
- The test `table_tag_tests.rs` pins each new code, name, and tag.

## [4.0.0] - 2026-12-20

### Changed

- The repository is a single crate again. The crate moved from `crates/multi-codec` to the repository root, and the workspace lint table moved into the crate's `[lints]` table.
- BREAKING. The `multi-codec-wire` crate is gone. Its code is back in `multi-codec`, and every wire form now lives in the `serde` module: `serde::multiformats` holds the unsigned varint form and `serde::vbare` holds the sealed VBARE form. The VBARE schemas moved to `schemas/vbare`, and the build script of `multi-codec` compiles them when the `vbare` feature is on.
- BREAKING. The `multi_codec::vbare` module moved to `multi_codec::serde::vbare`. It still carries `CodecVersioned`, `SCHEMA_VERSION`, `Versioned`, `WireError`, `codec_v1`, and the `generated` module. `Error::Wire` now wraps `multi_codec::serde::vbare::WireError`.
- BREAKING. The serde traits of `Codec` take exactly one wire form. A build with `serde` and neither or both of `multiformats` and `vbare` is a compile error. In binary formats, `Codec` serializes as the bytes of that form: the varint with `multiformats`, the sealed message with `vbare`. Human-readable formats keep the codec name. To use serde over the VBARE form, turn off the default features: `default-features = false, features = ["std", "serde", "vbare"]`. Without `serde`, one build can still carry both forms.
- BREAKING. The `serde` feature no longer implies `multiformats`.
- BREAKING. Every `multi-trait` impl of `Codec` (`EncodeInto` through `From<Codec> for Vec<u8>`, `TryDecodeFrom`, and `Null`) lives in `serde::multiformats` and needs the `multiformats` feature. `multi-trait` is now an optional dependency, and `Error::Multitrait` exists only with `multiformats`. A build with `default-features = false` and no other feature still gives the `Codec` enum with its names and codes.
- The `vbare` feature turns on `std`, because the `vbare` runtime needs it.
- The `multi-codec-tests` crate is gone. Its cross-form tests run in `multi-codec` as `tests/cross_form_tests.rs`, in a build with `multiformats` and `vbare` and without `serde`.
- The serde tests run as one pass per wire form: `tests/serde_multiformats_binary.rs` and `tests/serde_multiformats_readable.rs` in the multiformats build, and `tests/serde_vbare.rs` in the vbare build.

### Fixed

- `Codec`'s `Deserialize` impl now works with non-self-describing binary formats such as `postcard`. It used to call `deserialize_any` for every format, which `postcard` rejects, so any struct that held a `Codec` failed to decode. Binary formats now get `deserialize_bytes`, which matches what `Serialize` writes. Human-readable formats keep `deserialize_any`, so JSON still accepts both the codec name (`"ed25519-pub"`) and the wire bytes as an array (`[237, 1]`).
- A binary format no longer accepts the codec name as a text string. `Serialize` never writes that form for binary formats. CBOR byte strings and arrays of bytes still decode.
- The `codec_bench` benchmark declares the `serde` feature it uses.

### CI

- The crate no longer builds with `--all-features`. The MSRV check, lint, build, and test steps run once per valid feature set: the multiformats build (the default), the vbare build, and both forms without serde.

## [3.0.0] - 2026-12-20

### Changed

- BREAKING. The varint wire form is behind the `multiformats` feature. `EncodeInto`, `TryDecodeFrom`, `From<Codec> for Vec<u8>`, `TryFrom<&[u8]>`, and the prelude re-exports of `multi-trait` need `multiformats`. The feature is on by default, so a default build keeps the 2.0.0 wire bytes. A build with `default-features = false` gives the `Codec` enum with its names and codes, and must enable `multiformats` for the varint form. The `serde` feature implies `multiformats`.
- BREAKING. The repository is a Cargo workspace. The crate lives in `crates/multi-codec`. The build script finds `table.csv` through `CARGO_MANIFEST_DIR`, so generated files keep writing into `$OUT_DIR`.

### Added

- Sixteen table rows for the tectonic algorithms. The hybrid encapsulation keys `p256-mlkem768-pub` (`0x1233`) and `p384-mlkem1024-pub` (`0x1240`, tag `key`). The key establishment algorithms `mlkem-768` (`0xd04020`), `mlkem-1024` (`0xd04021`), `x25519-mlkem768` (`0xd04022`), `p256-mlkem768` (`0xd04023`), and `p384-mlkem1024` (`0xd04024`, new tag `kem`). The proof-of-possession generators `ml-dsa-87-pop` (`0xd04010`), `slh-dsa-sha2-256s-pop` (`0xd04011`), `slh-dsa-sha2-256f-pop` (`0xd04012`), `slh-dsa-shake256s-pop` (`0xd04013`), `slh-dsa-shake256f-pop` (`0xd04014`), `xmss-sha2-10-256-pop` (`0xd04015`), `xmss-sha2-16-256-pop` (`0xd04016`), `xmss-sha2-20-256-pop` (`0xd04017`), and `mock-kem-pop` (`0xd04018`, new tag `pop`; it is a development generator and its description names no standard). The `Codec` enum now has 902 variants (up from 886).
- The `Tag` enum, generated from the tag column of `table.csv`, and `Codec::tag()`. `Tag` has one variant per distinct table tag, carries `Display` and `name()`, and is `#[non_exhaustive]` so a future table update can add a tag.
- The sealed VBARE form and the `multi-codec-wire` crate. The `vbare` feature turns on `Codec::seal`, `Codec::open`, and the generated `codec_v1` schema module. A sealed message is the schema version as a little-endian `u16` and then the BARE `uint` varint of the code. `Codec::open` rejects a truncated input, trailing bytes, a non-shortest varint, a varint above 64 bits, and an unknown version through the new `Error::Wire` variant, and an unknown code through `Error::InvalidValue`. Known answers: `sha2-512` seals as `01 00 13`, the two-octet `p256-mlkem768-pub` as `01 00 b3 24`, and the three-octet `sm3-256` as `01 00 cd a6 01`. The uint bytes of each table code equal its varint bytes behind the header.
- The `multi-codec-tests` crate. It carries the cross-form tests of the varint and VBARE forms and is `publish = false`.

### Fixed

- The build script now writes the generated `table_gen.rs` into `$OUT_DIR` instead of writing to `src/table_gen.rs`.
  This is intended as a fix to docs.rs/multi-coded since it mounts the directory as read-only

### CI

- Added a macOS build job covering aarch64-apple-darwin and x86_64-apple-darwin on the self-hosted macOS runner pool.

## [2.0.0] - 2026-10-15

### Removed

- BREAKING. The `multiproof` codec (`0xd01330`, multiformat). The statement container retired. The self-describing evidence now lives in `multiproof-evidence` (`0xd04001`).
- BREAKING. The `wacc-script-with-pop` codec (`0xd01331`, multiformat). The script container split into `multiproof-prover` (`0xd04000`) and `multiproof-verifier` (`0xd04002`).

### Added

- Three codec entries for the multiproof script containers: `multiproof-prover` (`0xd04000`, multiformat), `multiproof-evidence` (`0xd04001`, multiformat), and `multiproof-verifier` (`0xd04002`, multiformat). The prover and verifier containers carry one wasm component script each. The evidence container carries the ordered attribute table, the proof-specific data, the kind identifier, and the position attributes.
- The `Codec` enum now has 886 variants (up from 885).

### Notes

- This is a major version bump. Removal of previously allocated codec values is a breaking change. Values that carry the removed codes no longer decode to a valid codec.

## [1.6.0] - 2026-10-08

### Changed

- Raised `rust-version` from 1.85 to 1.99. The CI MSRV job pins 1.99.0 and the README MSRV line reads 1.99. A minor release carries this change: a raised MSRV is possibly breaking per the Cargo book rules.
- Fixed the clippy 0.1.99 `assert_is_empty` findings in the edge-case, error, and integration test suites. `CodecName::len` and `CodecName::is_empty` are now `const fn`. The API changes are additive. No public item was removed or renamed.

## [1.5.0] - 2026-09-14

### Deprecated

- All 36 Classic McEliece codec variants (`mceliece*` and `x25519-mceliece348864`) now carry `#[deprecated]` attributes. Key-recovery attacks now solve the TII McEliece challenges; see [tii-solved](https://github.com/mjosaarinen/tii-solved) for the recovered keys. Uses of these variants emit compiler warnings. The variants remain compiled, matchable, and decodable so stored multicodec-tagged data keeps working.

## [1.4.0] - 2026-09-03

### Added

- Three new codec entries for the proof-of-possession framework: `multiproof` (`0xd01330`, multiformat), `wacc-script-with-pop` (`0xd01331`, multiformat), and `xeddsa-msig` (`0xd01332`, multisig).
- The `Codec` enum now has 885 variants (up from 882).

### Notes

- This is a minor version bump. The `Codec` enum is `#[non_exhaustive]`, so new variants are additive and do not break downstream match expressions.

## [1.3.0] - 2026-09-01

### Added

- 55 new codec entries for merkle-tree Lamport signatures (`lamport-merkle-*`): SHA3-512/384/256, SHA2-512/384/256, BLAKE2b-512, BLAKE2s-256, BLAKE3-256, and SHAKE-128/256 across five categories per digest — Pub (`0x1a64`-`0x1a6e`), Priv (`0x1a74`-`0x1a7e`), PrivShare (`0x1a84`-`0x1a8e`), Sig (`0x1a94`-`0x1a9e`), and SigShare (`0x1aa4`-`0x1aae`).
- The `Codec` enum now has 882 variants (up from 827).

## [1.2.1] - 2026-08-17

- Fix the `multi-trait` dependency to use published crate.

## [1.2.0] - 2026-08-13

### Added

- Synced the multicodec table from the BetterSign workspace. This adds 65 new codec entries: full Lamport signature variants (SHA2-256/384/512, BLAKE2b-512, BLAKE2s-256, BLAKE3-256, SHAKE-128/256 for Pub/Priv/PrivShare/Sig/SigShare), XMSS variants (SHA2-10/16/20-256 for Pub/Priv/Msig), additional McEliece variants, HQC key variants, SLH-DSA key variants, and other PQC codec entries that were in the workspace but not in the published crate.
- The `Codec` enum now has 827 variants (up from 762).

### Notes

- This is a minor version bump. The `Codec` enum is `#[non_exhaustive]`, so new variants are additive and do not break downstream match expressions.
- This sync unblocks Lamport and XMSS signature support in `multi-sig` (Phase 8) and `multi-key` (Phase 9) of the crate extraction plan.

## [1.1.1] - 2026-08-04

### Notes

- The crate never published a `1.1.0`. The publish of the `TrailingData` changes below used version `1.1.1`, so the section records release `1.1.1`.

### Security

- `TryFrom<&[u8]>` for `Codec` now rejects trailing bytes. The old impl discarded bytes after the codec varint. This could hide parsing bugs when a caller expected the full buffer to be consumed. The impl now returns `Error::TrailingData { consumed, remaining }` when bytes remain after the varint. To parse a stream with trailing data, use `Codec::try_decode_from`. It returns the codec and the remaining slice. That behavior did not change.
- Added the `Error::TrailingData` variant. `Error` is `#[non_exhaustive]`, so the variant is additive.
- Updated `Error::kind()` and `Error::context()` to cover `TrailingData`.

### Changed

- BREAKING. `TryFrom<&[u8]>` for `Codec` no longer discards trailing bytes. It returns `Error::TrailingData`. Code that depended on the discard behavior must switch to `Codec::try_decode_from`.
- The `TryFrom<&[u8]>` doc comment now documents the trailing-data rejection. It points to `try_decode_from` for stream use.
- Rewrote `README.md`, `SECURITY.md`, and `CHANGELOG.md` in ASD-STE100 strict mode. Removed marketing language, passive voice, and long sentences.

### Tests

- Added `test_try_from_bytes_no_trailing_ok`.
- Added `test_try_from_bytes_trailing_rejected`.
- Added `test_try_from_bytes_trailing_single_byte_rejected`.
- Added `test_try_decode_from_still_returns_trailing`. This test confirms `TryDecodeFrom` still returns the trailing slice.

## [1.0.5] - 2026-07-16

### Security

- Removed the unmaintained `serde_cbor` dev-dependency (RUSTSEC-2021-0127). Replaced it with `ciborium` (a maintained CBOR library) in all test and benchmark code.

### Changed

- Added the `cbor_to_vec` helper function in test modules and benchmarks. It wraps `ciborium::into_writer` to replace `serde_cbor::to_vec`.
- Replaced `serde_cbor::from_slice` with `ciborium::from_reader`. The call uses `bytes.as_slice()`, which implements `std::io::Read`.
- Replaced `serde_cbor::to_writer` with `ciborium::into_writer`.
- Replaced `serde_cbor::from_reader` with `ciborium::from_reader`. The API name is the same. The crate is different.

### Dependencies

- Removed the `serde_cbor = "0.11"` dev-dependency.
- Added the `ciborium = "0.2"` dev-dependency.
- The dependency count went from 112 to 110 crates.

## [1.0.4] - 2026-07-16

### Added

- `no_std` support. The crate now works in `no_std` environments with `alloc`. Added `#![cfg_attr(not(feature = "std"), no_std)]` and `#[cfg(not(feature = "std"))] extern crate alloc;` to `src/lib.rs`.
- `std` feature gate. `default = ["std", "serde"]`. The `std` feature enables `thiserror/std`, `serde/std`, and `multi-trait/std`.
- `no_std` CI job. The `ensure_no_std` job in `.github/workflows/rust.yml` builds for `thumbv6m-none-eabi` with `--no-default-features`.
- `no_std` documentation. Updated `README.md` and `src/lib.rs` doc comments with `no_std` recipes for both serde-off and serde-on configurations.
- Added `no_std` to the crate keywords.

### Changed

- `multi-trait` dependency now uses `default-features = false`. The `std` feature enables the `std` features of `multi-trait`.
- `thiserror` dependency now uses `default-features = false`.
- The `serde` feature now uses the `dep:serde` syntax.
- Added `#[cfg(not(feature = "std"))] use alloc::...` imports in `src/error.rs`, `src/types.rs`, `src/codec.rs`, and `src/serde/de.rs`. These imports provide `String`, `Vec`, `ToString`, and `format` in `no_std` mode.

## [1.0.3] - 2026-07-15

### Added

- `#![deny(unsafe_code)]` at the crate root and in `codec.rs`.
- `#[inline]` and `#[must_use]` on `Codec::code()` and `Codec::as_str()`.
- `#[must_use]` on `Error::invalid_name()`, `Error::invalid_value()`, `Error::negative_value()`, and `Error::kind()`.
- MSRV declared. `rust-version = "1.85"` in `Cargo.toml`. CI verifies the MSRV with a dedicated job.
- `cargo audit` job in CI.
- `cargo fmt --check` and `clippy -D warnings` steps in CI.
- Clippy lint configuration. `[lints.clippy]` with `pedantic`, `nursery`, and `cargo` groups set to `warn`. `[lints.rust] unsafe_code = "deny"`.
- `README.md` description and examples.

### Changed

- Edition 2024. Updated from Rust 2021.
- Signed integer `TryFrom` impls. Replaced `as u64` and `as i64` casts with `u64::from`, `i64::from`, and `u64::try_from` for infallible and fallible conversions. This resolves `clippy::cast_sign_loss` and `clippy::cast_possible_truncation`.
- `should_panic` tests. Added reasons to `test_invalid_value` and `test_invalid_name`.
- Resolved all clippy pedantic, nursery, and cargo warnings across source, tests, benchmarks, and examples.

## [1.0.2] - 2026-07-13

### Changed

- Updated `table.csv` to the latest multicodec specification. The update changed 1503 rows across codec additions, recategorizations, and removals.
- Updated `table_gen.rs` build script to handle the new table format.
- Updated the `multi-trait` dependency version.

## [1.0.1] - 2026-07-13

### Changed

- Updated `table.csv` with corrected codec names and categories.
- Updated `build.rs` for table generation compatibility.

## [1.0.0] - 2026-07-13

### Changed

- Synced from the bettersign workspace (`bs-multicodec` 0.7.0).
- Renamed the crate from `bs-multicodec` to `multi-codec`.
- Added the `types.rs` module with type-safe codec wrappers.
- Added a test suite for edge cases, errors, integration, proptests, and security.
- Initial published release on crates.io as `multi-codec`.

---

## Prior releases as `multicodec` (pre-rename)

## [multicodec 1.0.2] - 2024-05-07

### Changed

- Updated `table.csv` to the latest multicodec specification.
- Recategorized `vlad`, `provenance-log`, `provenance-log-entry`, and `nonce` codecs to their correct tag types.
- Recategorized `es256k`, `bls12_381-g1-sig`, `bls12_381-g2-sig`, and `eddsa` from `multisig` to `varsig` tag type.
- Recategorized `es256`, `es284`, `es512`, and `rs256` from `multisig` to `varsig` tag type.
- Removed `bls12_381-g1-sig-share` and `bls12_381-g2-sig-share` entries.
- Added `blake3-hashseq` (`0x80`) codec.
- Added `es256k-msig`, `bls12_381-g1-msig`, `bls12_381-g2-msig`, `eddsa-msig`, `bls12_381-g1-share-msig`, `bls12_381-g2-share-msig`, `lamport-msig`, `lamport-share-msig`, `es256-msig`, `es284-msig`, `es512-msig`, and `rs256-msig` multisig codecs.

## [multicodec 1.0.1] - 2024-05-07

### Changed

- Updated the LICENSE copyright notice to "Copyright 2024 Cryptid Technologies, Inc."

## [multicodec 1.0.0] - 2024-04-14

### Added

- `Null` impl for `Codec`.
- Lamport key and signature types.
- BLS12-381 signature shares, secret key shares, and public key shares.
- `Display`, `Default`, `Ord`, `PartialOrd`, `Hash`, `Copy`, and `PartialEq` for `Error`.
- Multisig sigil support.
- Provenance-log and provenance-log-entry codecs.
- `CodecInfo` trait.
- Serde serialization with human-readable and binary modes.
- `TryDecodeFrom` and `EncodeInto` impls.
- `Into<u128>` and `Into<u64>` for `Codec`.
- `TryFrom<&str>` and `From<Codec> for &str` for canonical string names.
- ChaCha20-Poly1305 encryption scheme codec.
- Varuint codec support.
- Code generation from `table.csv` at build time.

### Changed

- Reworked the interface to use `multi-trait` traits.
- Switched the codec numeric type from `u128` to `u64`.
- Moved `CodecInfo` and `EncodingInfo` to the `multi-util` crate.
- Cleaned up imports and exports.

[4.1.0]: https://github.com/cryptidtech/multi-codec/compare/v4.0.0...v4.1.0
[4.0.0]: https://github.com/cryptidtech/multi-codec/compare/v3.0.0...v4.0.0
[2.0.0]: https://github.com/cryptidtech/multi-codec/compare/v1.6.0...v2.0.0
[1.6.0]: https://github.com/cryptidtech/multi-codec/compare/v1.5.0...v1.6.0
[1.1.0]: https://github.com/cryptidtech/multi-codec/compare/v1.0.5...v1.1.0
[1.0.5]: https://github.com/cryptidtech/multi-codec/compare/v1.0.4...v1.0.5
[1.0.4]: https://github.com/cryptidtech/multi-codec/compare/v1.0.3...v1.0.4
[1.0.3]: https://github.com/cryptidtech/multi-codec/compare/v1.0.0...v1.0.3
[1.0.2]: https://github.com/cryptidtech/multi-codec/releases/tag/v1.0.2
[1.0.1]: https://github.com/cryptidtech/multi-codec/releases/tag/v1.0.1
[1.0.0]: https://github.com/cryptidtech/multi-codec/releases/tag/multi-codec-v1.0.0
[multicodec 1.0.2]: https://github.com/cryptidtech/multi-codec/releases/tag/v1.0.2
[multicodec 1.0.1]: https://github.com/cryptidtech/multi-codec/releases/tag/v1.0.1
[multicodec 1.0.0]: https://github.com/cryptidtech/multi-codec/releases/tag/v1.0.0
