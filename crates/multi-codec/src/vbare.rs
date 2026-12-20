// SPDX-License-Identifier: MIT or Apache-2.0
//! The sealed VBARE form of the code
//!
//! One sealed message is the schema version as a little-endian `u16` of two
//! bytes, and then the BARE `uint` varint of the code. The [`Versioned`]
//! envelope of [`CodecVersioned`] gives the framing, and it rejects a
//! truncated input, trailing bytes, a varint that is not in its shortest
//! form, a varint above 64 bits, and an unsupported version, so one sealed
//! byte string carries one value.
//!
//! The wire type of the `codec` schema is [`codec_v1::Codec`], an alias of
//! `u64`. The existing `From<Codec> for u64` converts a codec to the wire
//! type, and `TryFrom<u64> for Codec` converts back and rejects an unknown
//! code. A build with the `multiformats` and `vbare` features has both forms,
//! and the sealed bytes of one code are its varint bytes behind the header.

use vbare::Wire;

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use crate::{Codec, Error};

/// The generated schema module of the `codec` folder: the code as one BARE
/// `uint`
pub use multi_codec_wire::codec_v1;

/// The versioned envelope of the code
pub use multi_codec_wire::CodecVersioned;

/// An error of the sealed VBARE form
pub use multi_codec_wire::WireError;

/// The versioned-framing trait of the `vbare` runtime
pub use vbare::Versioned;

/// The schema version of the sealed form: the `v1.bare` schema of the
/// `codec` folder
///
/// [`Codec::seal`] writes this version behind the two-byte header, and
/// [`Codec::open`] rejects every other version.
pub const SCHEMA_VERSION: u16 = CodecVersioned::LATEST;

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
        let code = CodecVersioned::decode(vbare::Bytes::copy_from_slice(sealed))
            .map_err(|e| Error::Wire(WireError::from(e)))?;
        Self::try_from(code)
    }
}
