// SPDX-License-Identifier: MIT or Apache-2.0
//! # multi-codec
//!
//! Implementation of the [Multicodec](https://github.com/multiformats/multicodec)
//! specification for self-describing protocol and encoding identifiers.
//!
//! ## Overview
//!
//! Multicodec is a self-describing multiformat that provides a way to uniquely
//! identify protocols, encodings, cryptographic algorithms, and other systems.
//! Each codec has:
//! - A unique numeric identifier (code)
//! - A human-readable name
//! - A canonical string representation
//!
//! This crate provides the [`Codec`] enum with 570+ variants representing all
//! standardized multicodec identifiers from the official specification.
//!
//! ## Features
//!
//! - **570+ Codec Variants**: All standardized multicodec identifiers
//! - **Type-Safe Conversions**: `TryFrom`/`Into` for all numeric types and strings
//! - **Serde Support**: JSON and binary serialization (feature-gated), over
//!   the varint or the sealed VBARE wire form
//! - **`no_std` Support**: Works in `no_std` environments with `alloc`
//! - **Zero Unsafe Code**: Completely safe Rust implementation
//! - **Thread-Safe**: All types are `Send + Sync`
//! - **Type Safety**: Optional newtype wrappers ([`CodecCode`], [`CodecName`])
//! - **Rich Errors**: Detailed error messages with context
//! - **Performance**: Optimized for speed with zero-copy operations where possible
//!
//! ## Quick Start
//!
//! ### Basic Usage
//!
//! ```rust
//! use multi_codec::Codec;
//!
//! // Create codec from name
//! let codec = Codec::try_from("ed25519-pub")?;
//! assert_eq!(codec, Codec::Ed25519Pub);
//!
//! // Get codec properties
//! assert_eq!(codec.code(), 0xED);
//! assert_eq!(codec.as_str(), "ed25519-pub");
//! assert_eq!(format!("{:?}", codec), "ed25519-pub (0xed)");
//! # Ok::<(), multi_codec::Error>(())
//! ```
//!
//! ### Wire Forms
//!
//! The [`serde`] module holds the two wire forms, each behind its own
//! feature: `serde::multiformats` (the unsigned varint, the default) and
//! `serde::vbare` (the sealed VBARE message). See those modules for their
//! examples.
//!
//! ### Working with Codes and Names
//!
//! ```rust
//! use multi_codec::Codec;
//!
//! // From numeric code
//! let codec = Codec::try_from(0x12u64)?;
//! assert_eq!(codec, Codec::Sha2256);
//!
//! // From string name
//! let codec = Codec::try_from("sha2-256")?;
//! assert_eq!(codec, Codec::Sha2256);
//!
//! // Get code and name
//! assert_eq!(codec.code(), 0x12);
//! assert_eq!(codec.as_str(), "sha2-256");
//! # Ok::<(), multi_codec::Error>(())
//! ```
//!
//! ### Serde Integration
//!
//! `Codec` serializes as its name in human-readable formats, and as the bytes
//! of the build's one wire form in binary formats.
//!
//! ```rust
//! # #[cfg(feature = "serde")]
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use multi_codec::Codec;
//! use serde::{Serialize, Deserialize};
//!
//! #[derive(Serialize, Deserialize, Debug, PartialEq)]
//! struct SignatureInfo {
//!     algorithm: Codec,
//!     public_key: Vec<u8>,
//! }
//!
//! let info = SignatureInfo {
//!     algorithm: Codec::Ed25519Pub,
//!     public_key: vec![1, 2, 3, 4],
//! };
//!
//! // Serialize to JSON (human-readable)
//! let json = serde_json::to_string(&info)?;
//! // JSON: {"algorithm":"ed25519-pub","public_key":[1,2,3,4]}
//!
//! // Deserialize from JSON
//! let deserialized: SignatureInfo = serde_json::from_str(&json)?;
//! assert_eq!(deserialized, info);
//! # Ok(())
//! # }
//! # #[cfg(not(feature = "serde"))]
//! # fn main() {}
//! ```
//!
//! ### Error Handling
//!
//! ```rust
//! use multi_codec::{Codec, Error};
//!
//! // Handle invalid names
//! match Codec::try_from("unknown-codec") {
//!     Ok(codec) => println!("Valid: {}", codec.as_str()),
//!     Err(Error::InvalidName { name }) => {
//!         eprintln!("Unknown codec name: {}", name);
//!         // Error includes link to valid codec table
//!     }
//!     Err(e) => eprintln!("Other error: {}", e),
//! }
//!
//! // Handle invalid codes
//! match Codec::try_from(0xDEADBEEFu64) {
//!     Ok(codec) => println!("Valid: {}", codec.as_str()),
//!     Err(Error::InvalidValue { code }) => {
//!         eprintln!("Unknown codec value: 0x{:x}", code);
//!     }
//!     Err(e) => eprintln!("Other error: {}", e),
//! }
//!
//! // Handle negative values
//! match Codec::try_from(-1i64) {
//!     Ok(codec) => println!("Valid: {}", codec.as_str()),
//!     Err(Error::NegativeValue { value }) => {
//!         eprintln!("Negative values not allowed: {}", value);
//!     }
//!     Err(e) => eprintln!("Other error: {}", e),
//! }
//! ```
//!
//! ## Type Safety with Newtypes
//!
//! For additional type safety, use the newtype wrappers:
//!
//! ```rust
//! use multi_codec::{Codec, CodecCode, CodecName};
//!
//! // Type-safe code value
//! let code = CodecCode::new(0xED);
//! assert_eq!(code.get(), 0xED);
//! assert_eq!(code.to_string(), "0xed");
//!
//! // Type-safe name
//! let name = CodecName::new("sha2-256");
//! assert_eq!(name.as_str(), "sha2-256");
//! assert!(!name.is_identity());
//! ```
//!
//! ## Thread Safety
//!
//! All types in this crate are `Send + Sync` and can be safely shared between threads:
//!
//! ```rust
//! use std::sync::Arc;
//! use std::thread;
//! use multi_codec::Codec;
//!
//! let codec = Arc::new(Codec::Ed25519Pub);
//! let handle = thread::spawn(move || {
//!     println!("Codec: {} (0x{:x})", codec.as_str(), codec.code());
//! });
//! handle.join().unwrap();
//! ```
//!
//! ## Performance Characteristics
//!
//! - **Codec enum**: Zero-cost abstraction, `Copy` type (no heap allocations)
//! - **String lookups**: O(1) hash table lookups
//! - **Code lookups**: sequential match on the generated enum (the compiler may
//!   optimize large matches to a jump table, but O(log n) is not guaranteed)
//! - **Encoding**: Stack-allocated buffers (no heap allocation)
//! - **Hash**: Direct u64 hashing (no intermediate allocation)
//! - **Serialization**: Stack-allocated arrays (no heap allocation)
//!
//! ## Security
//!
//! This crate follows strict security practices:
//!
//! - **No unsafe code**: Completely safe Rust implementation
//! - **Input validation**: All conversions validate input ranges
//! - **`DoS` protection**: Size limits on deserialization (19 bytes for the varint form, 12 for the sealed form)
//! - **Integer overflow protection**: Negative value checks in signed conversions
//! - **Error handling**: All errors return `Result` types, no panics on invalid input
//! - **Thread safety**: All types are `Send + Sync` with no shared mutable state
//!
//! ## Multicodec Table
//!
//! The codec table is generated at build time from the official
//! [Multicodec Table CSV](https://github.com/multiformats/multicodec/blob/master/table.csv).
//! This ensures the crate stays synchronized with the specification.
//!
//! To update the table, replace `table.csv` and rebuild.
//!
//! ## Feature Flags
//!
//! - **`std`** (default): Enables `std` support (pulls in `std`-gated features of dependencies)
//! - **`multiformats`** (default): The unsigned varint wire form and the
//!   `multi-trait` impls of `Codec`, in `serde::multiformats`
//! - **`serde`** (default): The serde traits of `Codec`
//! - **`vbare`**: The sealed VBARE wire form, in `serde::vbare`. Needs `std`.
//!
//! The serde traits need exactly one wire form. A build with `serde` and
//! neither or both of `multiformats` and `vbare` does not compile. To use
//! serde over the VBARE form, turn off the default features:
//!
//! ```toml
//! [dependencies]
//! multi-codec = { version = "4.0", default-features = false, features = ["std", "serde", "vbare"] }
//! ```
//!
//! ### `no_std` Support
//!
//! This crate works in `no_std` environments with `alloc`. Disable the default
//! features and pick the varint form:
//!
//! ```toml
//! [dependencies]
//! multi-codec = { version = "4.0", default-features = false, features = ["multiformats"] }
//! ```
//!
//! A build with `default-features = false` and no other feature gives the
//! `Codec` enum with its names and codes, and no wire form. To use serde
//! under `no_std`, add the `serde` feature to `multiformats`:
//!
//! ```toml
//! [dependencies]
//! multi-codec = { version = "4.0", default-features = false, features = ["multiformats", "serde"] }
//! ```
//!
//! ## Common Patterns
//!
//! ### Using in Data Structures
//!
//! ```rust
//! use multi_codec::Codec;
//! use std::collections::HashMap;
//!
//! // Codec as HashMap key
//! let mut algorithms = HashMap::new();
//! algorithms.insert(Codec::Sha2256, "SHA-256");
//! algorithms.insert(Codec::Sha2512, "SHA-512");
//! algorithms.insert(Codec::Blake3, "BLAKE3");
//!
//! assert_eq!(algorithms.get(&Codec::Sha2256), Some(&"SHA-256"));
//! ```
//!
//! ## Examples
//!
//! See the [Multicodec specification](https://github.com/multiformats/multicodec)
//! and the crate-level examples in this file for additional usage.
//!
//! ## Specification Compliance
//!
//! This crate implements the [Multicodec specification](https://github.com/multiformats/multicodec)
//! and maintains compatibility with the official codec table.

#![warn(missing_docs)]
#![deny(
    unsafe_code,
    trivial_casts,
    trivial_numeric_casts,
    unused_import_braces,
    unused_qualifications
)]
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
extern crate alloc;

/// Errors produced by this library
pub mod error;
pub use error::Error;

/// Codec enum definition from the table
pub mod codec;
pub use codec::Codec;
pub use codec::Tag;

/// Type-safe wrappers for codec identifiers
pub mod types;
pub use types::{CodecCode, CodecName};

/// The wire forms and the serde traits of [`Codec`]
pub mod serde;

/// Commonly used items
///
/// ```
/// use multi_codec::prelude::*;
///
/// let codec = Codec::try_from("sha2-256")?;
/// assert_eq!(codec.code(), 0x12);
/// # Ok::<(), multi_codec::Error>(())
/// ```
pub mod prelude {
    pub use super::{codec::*, error::*, types::*};

    // re-exports
    #[cfg(feature = "multiformats")]
    pub use multi_trait::{EncodeInto, TryDecodeFrom};
}
