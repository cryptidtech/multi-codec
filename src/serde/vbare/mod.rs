// SPDX-License-Identifier: MIT or Apache-2.0
//! The sealed VBARE wire form of the code
//!
//! Present only with the `vbare` feature. One sealed message is the schema
//! version as a little-endian `u16` of two bytes, and then the BARE `uint`
//! varint of the code. The [`Versioned`] envelope of [`CodecVersioned`] gives
//! the framing, and it rejects a truncated input, trailing bytes, a varint
//! that is not in its shortest form, a varint above 64 bits, and an
//! unsupported version, so one sealed byte string carries one value. With the
//! `serde` feature, the binary serde form of a codec is its sealed bytes.
//!
//! The build script compiles the schemas of the crate's `schemas/vbare`
//! directory into the [`generated`] module. The wire type of the `codec`
//! schema is [`codec_v1::Codec`], an alias of `u64`. The existing
//! `From<Codec> for u64` converts a codec to the wire type, and
//! `TryFrom<u64> for Codec` converts back and rejects an unknown code.
//!
//! ```
//! use multi_codec::{
//!     serde::vbare::{CodecVersioned, SCHEMA_VERSION, Versioned},
//!     Codec,
//! };
//!
//! let codec = Codec::try_from("sha2-512")?;
//!
//! // A sealed message is the schema version as a little-endian `u16`, then
//! // the BARE `uint` varint of the code
//! assert_eq!(codec.seal(), vec![0x01, 0x00, 0x13]);
//! assert_eq!(Codec::open(&codec.seal())?, codec);
//!
//! // The envelope gives the same bytes
//! assert_eq!(
//!     CodecVersioned::seal_to_vec(&u64::from(codec), SCHEMA_VERSION)?,
//!     codec.seal()
//! );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use ::vbare::Wire;

use crate::{Codec, Error};

/// The schema modules the build script writes into `OUT_DIR`, one module per
/// schema folder and version.
///
/// This one module carries an approved deviation from the crate lint rules:
/// the generated code carries no item documents and clippy flags parts of it,
/// so the allow list is scoped to it.
#[allow(missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
#[rustfmt::skip]
pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/combined_imports.rs"));
}

/// The generated schema module of the `codec` folder: the code as one BARE
/// `uint`
pub use generated::codec_v1;

/// The error of the sealed VBARE form
pub mod error;
pub use error::WireError;

/// The versioned envelopes, one per top-level schema type
pub mod versioned;
pub use versioned::CodecVersioned;

/// The versioned-framing trait of the `vbare` runtime, re-exported because
/// the envelope methods on [`CodecVersioned`] come from it
pub use ::vbare::Versioned;

/// The schema version of the sealed form: the `v1.bare` schema of the
/// `codec` folder
///
/// [`Codec::seal`] writes this version behind the two-byte header, and
/// [`Codec::open`] rejects every other version.
pub const SCHEMA_VERSION: u16 = CodecVersioned::LATEST;

/// The longest sealed message the serde form reads from a sequence: the
/// two-byte header and the ten bytes of the largest `u64` varint
#[cfg(feature = "serde")]
pub(crate) const MAX_WIRE_LEN: usize = 12;

/// The sealed bytes of `codec`, as the binary serde form writes them
#[cfg(feature = "serde")]
pub(crate) fn to_wire(codec: Codec) -> Vec<u8> {
    codec.seal()
}

/// The codec of one sealed message, exactly as the binary serde form reads it
///
/// # Errors
///
/// Returns the errors of [`Codec::open`].
#[cfg(feature = "serde")]
pub(crate) fn from_wire(bytes: &[u8]) -> Result<Codec, Error> {
    Codec::open(bytes)
}

impl Codec {
    /// The sealed VBARE bytes of the codec
    ///
    /// The bytes are the schema version as a little-endian `u16`, and then
    /// the BARE `uint` varint of the code. This is the envelope of
    /// [`CodecVersioned`] at [`SCHEMA_VERSION`], so
    /// `CodecVersioned::seal_to_vec` at that version gives the same bytes.
    ///
    /// ```
    /// use multi_codec::Codec;
    ///
    /// let codec = Codec::try_from("sha2-512")?;
    /// assert_eq!(codec.seal(), vec![0x01, 0x00, 0x13]);
    /// # Ok::<(), multi_codec::Error>(())
    /// ```
    #[must_use]
    pub fn seal(&self) -> Vec<u8> {
        let code = u64::from(*self);
        let mut sealed = Vec::with_capacity(CodecVersioned::sealed_len(&code));
        sealed.extend_from_slice(&SCHEMA_VERSION.to_le_bytes());
        // The encoding of the BARE `uint` cannot fail, so the seal at the
        // newest schema version cannot fail with it.
        <codec_v1::CodecWire as Wire>::encode(&code, &mut sealed);
        sealed
    }

    /// Opens the sealed VBARE bytes of a codec
    ///
    /// The bytes carry the schema version header and the BARE `uint` varint
    /// of the code, exactly the bytes [`Codec::seal`] writes for the same
    /// codec.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Wire`] when the bytes break the framing rules: a
    /// truncated input, trailing bytes, a varint that is not in its shortest
    /// form, a varint above 64 bits, or a version the schema does not carry.
    /// Returns [`Error::InvalidValue`] when the envelope is well formed but
    /// carries a code that the table does not know.
    ///
    /// ```
    /// use multi_codec::Codec;
    ///
    /// let codec = Codec::open(&[0x01, 0x00, 0x13])?;
    /// assert_eq!(codec, Codec::Sha2512);
    /// # Ok::<(), multi_codec::Error>(())
    /// ```
    pub fn open(sealed: &[u8]) -> Result<Self, Error> {
        let code = CodecVersioned::decode(::vbare::Bytes::copy_from_slice(sealed))
            .map_err(|e| Error::Wire(WireError::from(e)))?;
        Self::try_from(code)
    }
}
