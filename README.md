[![](https://img.shields.io/badge/made%20by-Cryptid%20Technologies-gold.svg?style=flat-square)](https://cryptid.tech/)
[![](https://img.shields.io/badge/project-provenance-purple.svg?style=flat-square)](https://github.com/cryptidtech/provenance-specifications/)
[![](https://img.shields.io/badge/project-multiformats-blue.svg?style=flat-square)](https://github.com/multiformats/multiformats/)

[![Build Status](https://github.com/cryptidtech/multi-codec/actions/workflows/rust.yml/badge.svg)](https://github.com/cryptidtech/multi-codec/actions)
[![License](https://img.shields.io/crates/l/multi-codec?style=flat-square)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/multi-codec?style=flat-square)](https://crates.io/crates/multi-codec)
[![Documentation](https://docs.rs/multi-codec/badge.svg?style=flat-square)](https://docs.rs/multi-codec)

# multi-codec

Rust implementation of the [multicodec](https://github.com/multiformats/multicodec) specification. The crate provides self-describing protocol and encoding identifiers.

## Overview

Multicodec is a self-describing multiformat. It identifies protocols, encodings, cryptographic algorithms, and other systems. Each codec has a unique numeric identifier (code), a human-readable name, and a canonical string representation.

The repository is a Cargo workspace. The crate lives in `crates/multi-codec`. Its `serde` module holds the two wire forms: `serde::multiformats` (the unsigned varint) and `serde::vbare` (the sealed, versioned VBARE message). The VBARE schemas live in `crates/multi-codec/schemas/vbare`.

This crate provides the `Codec` enum with 570+ variants. The variants represent all standardized multicodec identifiers from the official specification. A build script generates the enum and its conversions from `table.csv`. The crate keeps `table.csv` in sync with the [official multicodec table](https://github.com/multiformats/multicodec/blob/master/table.csv).

## Table of Contents

- [Features](#features)
- [Install](#install)
- [Usage](#usage)
  - [Basic Usage](#basic-usage)
  - [Encoding and Decoding](#encoding-and-decoding)
  - [The VBARE Form](#the-vbare-form)
  - [Working with Codes and Names](#working-with-codes-and-names)
  - [Serde Integration](#serde-integration)
  - [Error Handling](#error-handling)
  - [Type-Safe Newtypes](#type-safe-newtypes)
  - [Sequential Codec Handling](#sequential-codec-handling)
- [CLI Example](#cli-example)
- [Testing](#testing)
- [Updating the Codec Table](#updating-the-codec-table)
- [Feature Flags](#feature-flags)
- [Security](#security)
- [Maintainers](#maintainers)
- [Contribute](#contribute)
- [License](#license)

## Features

| Feature | Default | Meaning |
|---|---|---|
| `multiformats` | on | The varint wire form in `serde::multiformats`: the `multi-trait` impls of `Codec` (`EncodeInto`, `TryDecodeFrom`, `Null`) and the byte conversions. |
| `serde` | on | The serde traits of `Codec`. Needs exactly one of `multiformats` and `vbare`. |
| `std` | on | The standard library build. Turn it off for `no_std` with `alloc`. |
| `vbare` | off | The sealed VBARE wire form in `serde::vbare`: `Codec::seal` and `Codec::open`. Needs `std`. |
| `deprecated`, `legacy_chacha20_fallback`, `wasm` | off | Alias feature names that the shared family CI workflow turns on. No code gates on them. |

Other properties:

- 570+ codec variants. All standardized multicodec identifiers.
- Type-safe conversions. `TryFrom` and `Into` for all numeric types and strings.
- `no_std` support. The crate works in `no_std` environments with `alloc`.
- Zero unsafe code. `#![deny(unsafe_code)]` is set at the crate root.
- Thread-safe. All types are `Send + Sync`.
- Type-safe newtypes. `CodecCode` and `CodecName` wrappers.

## Install

Add this to your `Cargo.toml`:

```toml
[dependencies]
multi-codec = "4.0"
```

A default build carries the varint form and serde. For `no_std` environments, disable the default features and keep `multiformats`:

```toml
[dependencies]
multi-codec = { version = "4.0", default-features = false, features = ["multiformats"] }
```

A build with `default-features = false` gives the `Codec` enum with its names and codes, and no wire form.

To use serde under `no_std`, enable `serde` together with `multiformats`:

```toml
[dependencies]
multi-codec = { version = "4.0", default-features = false, features = ["multiformats", "serde"] }
```

To use serde over the sealed VBARE form, turn off the default features, which carry `multiformats`:

```toml
[dependencies]
multi-codec = { version = "4.0", default-features = false, features = ["std", "serde", "vbare"] }
```

The serde traits need exactly one wire form. A build with `serde` and neither or both of `multiformats` and `vbare` does not compile. Without `serde`, a build can carry both forms:

```toml
[dependencies]
multi-codec = { version = "4.0", default-features = false, features = ["std", "multiformats", "vbare"] }
```

MSRV: Rust 1.99 (Edition 2024).

## Usage

### Basic Usage

```rust
use multi_codec::Codec;

// Create codec from name
let codec = Codec::try_from("ed25519-pub")?;
assert_eq!(codec, Codec::Ed25519Pub);

// Get codec properties
assert_eq!(codec.code(), 0xED);
assert_eq!(codec.as_str(), "ed25519-pub");
assert_eq!(format!("{:?}", codec), "ed25519-pub (0xed)");
# Ok::<(), multi_codec::Error>(())
```

### Encoding and Decoding

The `multiformats` form encodes codecs as unsigned varints via the `multi-trait` crate:

```rust
use multi_codec::Codec;
use multi_trait::TryDecodeFrom;

let codec = Codec::Sha2256;

// Encode to varint bytes
let bytes: Vec<u8> = codec.into();
assert_eq!(bytes, vec![0x12]); // Sha2-256 encodes as a single byte

// Decode from bytes (returns remaining slice for streaming)
let (decoded, remaining) = Codec::try_decode_from(&bytes)?;
assert_eq!(decoded, codec);
assert!(remaining.is_empty());
# Ok::<(), multi_codec::Error>(())
```

### The VBARE Form

The `vbare` feature gives the sealed VBARE wire in `serde::vbare`. A sealed message is the schema version as a little-endian `u16` and then the BARE `uint` varint of the code:

```rust
use multi_codec::Codec;

// Seal a codec
let codec = Codec::Sha2512;
assert_eq!(codec.seal(), vec![0x01, 0x00, 0x13]);

// Open the sealed bytes again
assert_eq!(Codec::open(&[0x01, 0x00, 0x13])?, codec);

// The open rejects a truncated input, trailing bytes, a varint that
// is not in its shortest form, a varint above 64 bits, an unknown
// version, and an unknown code
assert!(Codec::open(&[0x01]).is_err());
# Ok::<(), multi_codec::Error>(())
```

A build without `serde` can carry both forms, and the sealed bytes of a code are its varint bytes behind the header. With `serde`, a build carries exactly one form.

### Working with Codes and Names

```rust
use multi_codec::Codec;

// From numeric code
let codec = Codec::try_from(0x12u64)?;
assert_eq!(codec, Codec::Sha2256);

// From string name
let codec = Codec::try_from("sha2-256")?;
assert_eq!(codec, Codec::Sha2256);

// Get code and name
assert_eq!(codec.code(), 0x12);
assert_eq!(codec.as_str(), "sha2-256");
# Ok::<(), multi_codec::Error>(())
```

Signed integer conversions reject negative values:

```rust
use multi_codec::{Codec, Error};

match Codec::try_from(-1i64) {
    Err(Error::NegativeValue { value }) => eprintln!("Negative not allowed: {}", value),
    _ => unreachable!(),
}
```

### Serde Integration

With the `serde` feature on by default, `Codec` serializes as its name in human-readable formats (JSON, TOML). In binary formats (CBOR, postcard) it serializes as the bytes of the build's one wire form: the varint with `multiformats`, the sealed message with `vbare`. Deserialization accepts the name, the wire bytes, and the wire bytes written as a sequence:

```rust
use multi_codec::Codec;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct SignatureInfo {
    algorithm: Codec,
    public_key: Vec<u8>,
}

let info = SignatureInfo {
    algorithm: Codec::Ed25519Pub,
    public_key: vec![1, 2, 3, 4],
};

// Serialize to JSON (human-readable - codec name string)
let json = serde_json::to_string(&info)?;
assert!(json.contains("ed25519-pub"));

// Deserialize from JSON
let deserialized: SignatureInfo = serde_json::from_str(&json)?;
assert_eq!(deserialized, info);
# Ok::<(), Box<dyn std::error::Error>>(())
```

### Error Handling

All conversion errors return `Result` with a structured `Error` enum:

```rust
use multi_codec::{Codec, Error};

// Handle invalid names
match Codec::try_from("unknown-codec") {
    Err(Error::InvalidName { name }) => {
        eprintln!("Unknown codec name: {}", name);
    }
    Err(e) => eprintln!("Other error: {}", e),
    Ok(_) => unreachable!(),
}

// Handle invalid codes
match Codec::try_from(0xDEADBEEFu64) {
    Err(Error::InvalidValue { code }) => {
        eprintln!("Unknown codec value: 0x{:x}", code);
    }
    Err(e) => eprintln!("Other error: {}", e),
    Ok(_) => unreachable!(),
}
```

### Type-Safe Newtypes

For additional type safety, use the newtype wrappers:

```rust
use multi_codec::{CodecCode, CodecName};

// Type-safe code value
let code = CodecCode::new(0xED);
assert_eq!(code.get(), 0xED);
assert_eq!(code.to_string(), "0xed");

// Type-safe name
let name = CodecName::new("sha2-256");
assert_eq!(name.as_str(), "sha2-256");
assert!(!name.is_identity());
```

### Sequential Codec Handling

You can encode multiple codecs into one buffer and decode them back in order:

```rust
use multi_codec::Codec;
use multi_trait::{TryDecodeFrom, EncodeIntoBuffer};

let codecs = vec![Codec::Identity, Codec::Sha2256, Codec::Ed25519Pub];

// Encode all codecs into one buffer
let mut buffer = Vec::new();
for codec in &codecs {
    let code: u64 = (*codec).into();
    code.encode_into_buffer(&mut buffer);
}

// Decode them back sequentially
let mut remaining = buffer.as_slice();
for expected in &codecs {
    let (code, rest) = u64::try_decode_from(remaining)?;
    let decoded = Codec::try_from(code)?;
    assert_eq!(decoded, *expected);
    remaining = rest;
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

## CLI Example

The crate includes a varuint encode/decode example in `examples/uvi.rs`:

```bash
# Encode a hex number as varuint
cargo run --example uvi -- -e 012c

# Decode a hex-encoded varuint
cargo run --example uvi -- -d ac02
```

## Testing

The workspace runs unit, integration, property-based, security, schema-layout, cross-form, serde, and doc-test suites. The serde traits take one wire form, so the crate does not build with `--all-features`. Each feature set runs its own tests:

```bash
# The multiformats build: both serde passes of the varint form
# (serde_multiformats_binary and serde_multiformats_readable)
cargo test

# The vbare build: the serde pass of the sealed form (serde_vbare)
cargo test --no-default-features --features std,serde,vbare

# Both forms without serde: the cross-form tests
cargo test --no-default-features --features std,multiformats,vbare --test cross_form_tests

# Single suites of the multiformats build
cargo test --test edge_case_tests
cargo test --test error_tests
cargo test --test integration_tests
cargo test --test proptest_tests
cargo test --test security_tests

# Run benchmarks
cargo bench

# Run the example
cargo run --example uvi -- -e 012c
```

Linting and formatting:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --no-default-features --features std,serde,vbare -- -D warnings
cargo clippy --all-targets --no-default-features --features std,multiformats,vbare -- -D warnings
```

## Updating the Codec Table

A build script generates the codec enum from `table.csv` at the crate root of the member, `crates/multi-codec`. The build script `build.rs` parses the CSV. It checks that all codes, names, and tags are unique. It emits `table_gen.rs` into Cargo's build output directory (`$OUT_DIR`), which `src/codec.rs` includes. Generating into `$OUT_DIR` keeps the crate source tree writable-agnostic so it also builds on read-only checkouts such as docs.rs.

To update the table:

1. Replace `table.csv` with the latest version from the [official multicodec repository](https://github.com/multiformats/multicodec/blob/master/table.csv). You can also apply your local additions.
2. Run `cargo build`. The build script regenerates the included file in the build output directory.
3. Run `cargo test` to make sure the new codecs work.

If the CSV has duplicate codes or names, the build fails. The error names the offending row.

## Feature Flags

The table above lists every feature. The two wire forms are:

- The `multiformats` varint form in `serde::multiformats` (default, with `serde`).
- The `vbare` sealed form in `serde::vbare`.

The serde traits take exactly one of them. `serde` with neither or both is a compile error.

### Disabling Default Features

```toml
[dependencies]
multi-codec = { version = "4.0", default-features = false, features = ["multiformats"] }
```

## Security

- `#![deny(unsafe_code)]` is set at the crate root.
- All conversions check input ranges. Negative signed integers are rejected.
- Deserialization rejects varint input longer than 19 bytes. This protects against DoS.
- `TryFrom<&[u8]>` rejects trailing bytes after the codec varint. It returns `Error::TrailingData`. This prevents silent data loss. Use `Codec::try_decode_from` to parse from a stream with trailing data.
- All errors return `Result`. No path panics on invalid input.
- All types are `Send + Sync` with no shared mutable state.

## Maintainers

This repo: [@dhuseby](https://github.com/dhuseby).

Original author: [@gnunicorn](https://github.com/gnunicorn).

## Contribute

Contributions are welcome. Please check out [the issues](https://github.com/cryptidtech/multi-codec/issues).

### Development Guidelines

- Run `cargo fmt` before you commit.
- Run `cargo clippy -- -D warnings` to check for issues.
- Add tests for new features.
- Update documentation for API changes.
- Run the test suite of each feature set (see [Testing](#testing)). The crate does not build with `--all-features`.

## License

[MIT OR Apache-2.0](LICENSE) (c) Cryptid Technologies