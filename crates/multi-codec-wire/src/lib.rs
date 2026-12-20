// SPDX-License-Identifier: MIT or Apache-2.0
//! # multi-codec-wire
//!
//! The VBARE wire crate of multi-codec: the BARE schema of a codec sigil and the sealed,
//! versioned form of a code.
//!
//! The build script compiles the schemas in the `schemas` directory into the
//! [`generated`] module. A sealed message is the schema version as a little-endian
//! `u16` of two bytes, and then the BARE body. The body of a code is one BARE
//! `uint` varint. The decoder rejects a truncated input, trailing bytes, a varint
//! that is not the shortest form, a varint above 64 bits, and an unsupported
//! version, so one value has one byte string.
//!
//! ## Example
//!
//! Seal a code and decode it again:
//!
//! ```
//! use multi_codec_wire::{CodecVersioned, Versioned};
//!
//! let sealed = CodecVersioned::seal_to_vec(&0x13u64, 1)?;
//! assert_eq!(sealed, vec![0x01, 0x00, 0x13]);
//!
//! let decoded = CodecVersioned::decode(vbare::Bytes::from(sealed))?;
//! assert_eq!(decoded, 0x13);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The crate requires the standard library: the `vbare` 0.2 runtime uses `std`
//! and the crate gives no `no_std` build of itself.

#![warn(missing_docs)]
#![deny(
    unsafe_code,
    trivial_casts,
    trivial_numeric_casts,
    unused_import_braces,
    unused_qualifications
)]

/// The schema modules the build script writes into `OUT_DIR`, one module per schema folder and
/// version.
///
/// This one module carries an approved deviation from the crate lint rules: the generated code
/// carries no item documents and clippy flags parts of it, so the allow list is scoped to it.
#[allow(missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
#[rustfmt::skip]
pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/combined_imports.rs"));
}

/// The generated schema module of the `codec` folder: the code as a BARE `uint`.
pub use generated::codec_v1;

/// Errors produced by this library.
pub mod error;
pub use error::WireError;

/// The versioned envelopes, one per top-level schema type.
pub mod versioned;
pub use versioned::CodecVersioned;

/// The versioned-framing trait of the `vbare` runtime, re-exported because the envelope methods
/// on [`CodecVersioned`] come from it.
pub use vbare::Versioned;
