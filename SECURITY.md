# Security Policy

## Supported Versions

| Version | Supported |
| ------- | --------- |
| 5.0.x   | :white_check_mark: |
| < 5.0   | :x: |

## Overview

The `multi-codec` crate implements the [Multicodec](https://github.com/multiformats/multicodec) specification. It provides self-describing protocol and encoding identifiers. This document describes the security properties of the crate.

## `no_std` Support

The crate works in `no_std` environments with `alloc`. Disable the default features to remove the `std` dependency:

```toml
[dependencies]
multi-codec = { version = "5", default-features = false }
```

To use serde under `no_std`, enable only the `serde` feature:

```toml
[dependencies]
multi-codec = { version = "5", default-features = false, features = ["serde"] }
```

The `std` feature is on by default. It enables `thiserror/std`, `serde/std`, and `multi-trait/std`. Every feature set that CI tests keeps `std` on; builds without `std` are supported by configuration but not exercised by CI.

## Memory Safety

- No unsafe code. `[lints.rust] unsafe_code = "forbid"` in `Cargo.toml` forbids unsafe code at the crate root. A crate-local `allow(unsafe_code)` does not compile (E0453).
- Input validation. All conversions check input ranges. Negative signed integers return `Error::NegativeValue`.
- DoS protection. Deserialization rejects varint input longer than 9 octets for the `u64` codec codes; only `u128` accepts up to 19 octets. Oversized input returns `Err`. It does not allocate or panic.
- Trailing-data rejection. `TryFrom<&[u8]>` rejects bytes left after the codec varint. It returns `Error::TrailingData`. This prevents silent data loss when a caller expects the full buffer. To parse a stream with trailing data, use `Codec::try_decode_from`. It returns the codec and the remaining slice.
- All errors return `Result`. No path panics on invalid input.

## Reporting Vulnerabilities

Report security issues through the GitHub issue tracker. You can also report them privately to the maintainers.

## CI Trust Model

The CI runs on self-hosted runners. Those runners execute code from
branches of this same repository, so a pushed branch builds on them
with repository-scoped permissions. The `if:` guards exclude forked
pull requests: a fork pull request never runs on the self-hosted pool.
The maintainers accept the remaining same-repository trust risk
(this records the accepted risk of audit finding XC-11).
