// SPDX-License-Identifier: MIT or Apache-2.0
//! The multiformats wire form of the code: one unsigned varint
//!
//! Present only with the `multiformats` feature. This module holds every
//! `multi-trait` impl of [`Codec`] and the varint byte conversions. With the
//! `serde` feature, the binary serde form of a codec is its varint bytes.
//!
//! ## Encoding and decoding
//!
//! ```
//! use multi_codec::Codec;
//! use multi_trait::TryDecodeFrom;
//!
//! let codec = Codec::Sha2256;
//!
//! // Encode to varint bytes
//! let bytes: Vec<u8> = codec.into();
//! assert_eq!(bytes, vec![0x12]); // sha2-256 encodes as a single byte
//!
//! // Decode from bytes
//! let (decoded, remaining) = Codec::try_decode_from(&bytes)?;
//! assert_eq!(decoded, codec);
//! assert!(remaining.is_empty());
//! # Ok::<(), multi_codec::Error>(())
//! ```
//!
//! ## Sequential codec handling
//!
//! ```
//! use multi_codec::Codec;
//! use multi_trait::{EncodeIntoBuffer, TryDecodeFrom};
//!
//! // Encode multiple codecs sequentially
//! let codecs = vec![Codec::Identity, Codec::Sha2256, Codec::Ed25519Pub];
//!
//! let mut buffer = Vec::new();
//! for codec in &codecs {
//!     let code: u64 = (*codec).into();
//!     code.encode_into_buffer(&mut buffer);
//! }
//!
//! // Decode them back
//! let mut remaining = buffer.as_slice();
//! for expected in &codecs {
//!     let (decoded, rest) = Codec::try_decode_from(remaining)?;
//!     assert_eq!(decoded, *expected);
//!     remaining = rest;
//! }
//! # Ok::<(), multi_codec::Error>(())
//! ```

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use multi_trait::{EncodeInto, Null, TryDecodeFrom};

use crate::{Codec, Error};

/// The longest varint the serde form reads from a sequence
///
/// A `u64` varint needs at most 10 bytes. The limit keeps the margin of the
/// `u128` varint, 19 bytes, so a longer sequence is rejected before it is
/// buffered.
#[cfg(feature = "serde")]
pub(crate) const MAX_WIRE_LEN: usize = 19;

/// The varint bytes of a code, on the stack
#[cfg(feature = "serde")]
pub(crate) struct WireBytes {
    buf: [u8; MAX_WIRE_LEN],
    len: usize,
}

#[cfg(feature = "serde")]
impl AsRef<[u8]> for WireBytes {
    fn as_ref(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

/// The varint bytes of `codec`, as the binary serde form writes them
#[cfg(feature = "serde")]
pub(crate) fn to_wire(codec: Codec) -> WireBytes {
    use multi_trait::EncodeIntoArray;

    let (buf, len) = codec.code().encode_into_array();
    WireBytes { buf, len }
}

/// The codec of one varint, exactly as the binary serde form reads it
///
/// # Errors
///
/// Returns the errors of [`Codec::try_from`] for a byte slice: a malformed
/// varint, trailing bytes, or a code the table does not know.
#[cfg(feature = "serde")]
pub(crate) fn from_wire(bytes: &[u8]) -> Result<Codec, Error> {
    Codec::try_from(bytes)
}

impl Null for Codec {
    fn null() -> Self {
        Self::default()
    }

    fn is_null(&self) -> bool {
        *self == Self::null()
    }
}

/// Serialize a Codec as a unsigned varint in a `Vec<u8>`
impl From<Codec> for Vec<u8> {
    fn from(codec: Codec) -> Self {
        codec.code().encode_into()
    }
}

/// Try to deserialize a [`Codec`] from the unsigned varint at the start of
/// `bytes`.
///
/// # Trailing data
///
/// This impl requires `bytes` to contain exactly one varint and **nothing
/// else**. Any bytes following the codec varint are rejected with
/// [`Error::TrailingData`] so that callers do not silently drop trailing
/// data. Callers parsing a multicodec-tagged stream that may contain trailing
/// data should use [`TryDecodeFrom`] (via [`Codec::try_decode_from`])
/// instead, which returns both the codec and the remaining slice.
impl<'a> TryFrom<&'a [u8]> for Codec {
    type Error = Error;

    fn try_from(bytes: &'a [u8]) -> Result<Self, Error> {
        let (code, rest) = u64::try_decode_from(bytes)?;
        if !rest.is_empty() {
            return Err(Error::TrailingData {
                consumed: bytes.len() - rest.len(),
                remaining: rest.len(),
            });
        }
        Self::try_from(code)
    }
}

/// Try to deserialized a Codec from an unsigned varint byte slice and also
/// return the position in the byte slice after the value
impl<'a> TryDecodeFrom<'a> for Codec {
    type Error = Error;

    fn try_decode_from(bytes: &'a [u8]) -> Result<(Self, &'a [u8]), Self::Error> {
        let (code, ptr) = u64::try_decode_from(bytes)?;
        Ok((Self::try_from(code)?, ptr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_null() {
        let c1 = Codec::null();
        assert!(c1.is_null());
        let c2 = Codec::default();
        assert_eq!(c1, c2);
        assert!(c2.is_null());
    }

    #[test]
    fn test_encode_into() {
        let v: Vec<u8> = Codec::Ed25519Pub.into();
        assert_eq!(vec![0xED, 0x01], v);
    }

    // `TryFrom<&[u8]>` must reject trailing bytes after the codec varint,
    // while `TryDecodeFrom` keeps returning the remaining slice.

    #[test]
    fn test_try_from_bytes_no_trailing_ok() {
        // A single-varint buffer with no trailing bytes is accepted.
        let encoded: Vec<u8> = Codec::Sha2256.into();
        let codec = Codec::try_from(encoded.as_slice()).expect("no trailing");
        assert_eq!(codec, Codec::Sha2256);
    }

    #[test]
    fn test_try_from_bytes_trailing_rejected() {
        // A varint followed by extra bytes must be rejected with
        // TrailingData rather than silently discarding the remainder.
        let mut encoded: Vec<u8> = Codec::Ed25519Pub.into();
        encoded.extend_from_slice(&[0xAA, 0xBB, 0xCC]);

        match Codec::try_from(encoded.as_slice()) {
            Err(Error::TrailingData {
                consumed,
                remaining,
            }) => {
                assert_eq!(consumed, 2); // Ed25519Pub varint is 2 bytes
                assert_eq!(remaining, 3);
            }
            other => panic!("expected TrailingData, got {other:?}"),
        }
    }

    #[test]
    fn test_try_from_bytes_trailing_single_byte_rejected() {
        // Even a single trailing byte is rejected.
        let mut encoded: Vec<u8> = Codec::Identity.into();
        encoded.push(0x42);

        let result = Codec::try_from(encoded.as_slice());
        assert!(matches!(
            result,
            Err(Error::TrailingData { remaining: 1, .. })
        ));
    }

    #[test]
    fn test_try_decode_from_still_returns_trailing() {
        // The TryDecodeFrom impl is unaffected: it returns the remaining
        // slice so callers can continue parsing a stream.
        let mut encoded: Vec<u8> = Codec::Ed25519Pub.into();
        encoded.extend_from_slice(&[0xAA, 0xBB]);

        let (codec, rest) = Codec::try_decode_from(&encoded).expect("decode");
        assert_eq!(codec, Codec::Ed25519Pub);
        assert_eq!(rest, &[0xAA, 0xBB]);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_wire_bytes_are_the_varint() {
        let wire = to_wire(Codec::Ed25519Pub);
        assert_eq!(wire.as_ref(), &[0xED, 0x01]);
        assert_eq!(from_wire(wire.as_ref()).ok(), Some(Codec::Ed25519Pub));
    }
}
