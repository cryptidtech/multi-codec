// SPDX-License-Identifier: MIT or Apache-2.0
//! Multicodec enum and conversions
//!
//! This module contains the core [`Codec`] enum with 570+ variants representing
//! all multicodec identifiers, along with conversion implementations for various
//! types.
//!
//! The `Codec` enum is generated at build time from the official multicodec table.

#![deny(
    unsafe_code,
    trivial_casts,
    trivial_numeric_casts,
    unused_import_braces,
    unused_qualifications
)]
#![allow(missing_docs)]
// Allow because variants are generated
// The `build_codec_enum!` invocation in the generated `table_gen.rs` contains
// raw hex literals (e.g. `0xd03009`) for multicodec codes that clippy
// `unreadable_literal` would flag. These are generated from the official
// multicodec table and should not be hand-edited.
#![allow(clippy::unreadable_literal)]
use crate::Error;
#[cfg(all(not(feature = "std"), feature = "multiformats"))]
use alloc::vec::Vec;
use core::{
    fmt,
    hash::{Hash, Hasher},
};
use multi_trait::Null;
#[cfg(feature = "multiformats")]
use multi_trait::{EncodeInto, TryDecodeFrom};

macro_rules! build_codec_enum {
    {$( $val:expr => ( $(#[$vattr:meta])* $i:ident, $s:expr, $t:expr), )*} => {

        /// Codecs from the multicodec table
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Default, Eq, Ord, PartialEq, PartialOrd)]
        #[non_exhaustive]
        pub enum Codec {
            #[default]
            $( $(#[$vattr])* $i, )*
        }

        /// Convert from the canonical string name of the multicodec to the
        /// associated enum/value.
        #[allow(deprecated)]
        impl TryFrom<&str> for Codec {
            type Error = Error;

            fn try_from(s: &str) -> Result<Self, Self::Error> {
                match s {
                    $( $s => Ok(Codec::$i), )*
                    _ => Err(Error::invalid_name(s)),
                }
            }
        }

        /// Convert from the canonical string name of the multicodec to the
        /// associated enum/value, through `TryFrom`.
        #[allow(deprecated)]
        impl core::str::FromStr for Codec {
            type Err = Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::try_from(s)
            }
        }

        /// Convert a Codec into a type that implements `AsRef<str>`
        #[allow(deprecated)]
        impl From<Codec> for &str {
            fn from(codec: Codec) -> &'static str {
                match codec {
                    $( Codec::$i => $s, )*
                }
            }
        }

        /// Convert from the value of the multicodec to the associated enum/value.
        #[allow(deprecated)]
        impl TryFrom<u64> for Codec {
            type Error = Error;

            fn try_from(v: u64) -> Result<Self, Self::Error> {
                match v {
                    $( $val => Ok(Codec::$i), )*
                    _ => Err(Error::invalid_value(v)),
                }
            }
        }

        /// Convert a Codec into a u64
        #[allow(deprecated)]
        impl From<Codec> for u64 {
            fn from(codec: Codec) -> u64 {
                match codec {
                    $( Codec::$i => $val, )*
                }
            }
        }

        impl Hash for Codec {
            fn hash<H: Hasher>(&self, state: &mut H) {
                // Hash the u64 code directly instead of allocating a Vec
                let code: u64 = (*self).into();
                code.hash(state);
            }
        }

        /// Serialize a Codec as a unsigned varint in a `Vec<u8>`
        #[cfg(feature = "multiformats")]
        impl From<Codec> for Vec<u8> {
            fn from(codec: Codec) -> Vec<u8> {
                let v: u64 = codec.into();
                v.encode_into()
            }
        }

        /// Try to deserialize a [`Codec`] from the unsigned varint at the
        /// start of `bytes`.
        ///
        /// # Trailing data
        ///
        /// This impl requires `bytes` to contain exactly one varint and
        /// **nothing else**. Any bytes following the codec varint are
        /// rejected with [`Error::TrailingData`] so that callers do not
        /// silently drop trailing data. Callers parsing a multicodec-tagged
        /// stream that may contain trailing data should use
        /// [`TryDecodeFrom`] (via [`Codec::try_decode_from`]) instead, which
        /// returns both the codec and the remaining slice.
        #[cfg(feature = "multiformats")]
        impl<'a> TryFrom<&'a [u8]> for Codec {
            type Error = Error;

            fn try_from(bytes: &'a [u8]) -> Result<Codec, Error> {
                let (code, rest) = u64::try_decode_from(bytes)?;
                if !rest.is_empty() {
                    return Err(Error::TrailingData {
                        consumed: bytes.len() - rest.len(),
                        remaining: rest.len(),
                    });
                }
                Codec::try_from(code)
            }
        }

        /// Try to deserialized a Codec from an unsigned varint byte slice and
        /// also return the position in the byte slice after the value
        #[cfg(feature = "multiformats")]
        impl<'a> TryDecodeFrom<'a> for Codec {
            type Error = Error;

            fn try_decode_from(bytes: &'a [u8]) -> Result<(Self, &'a [u8]), Self::Error> {
                let (code, ptr) = u64::try_decode_from(bytes)?;
                Ok((Codec::try_from(code)?, ptr))
            }
        }

        impl TryFrom<u8> for Codec {
            type Error = Error;

            fn try_from(code: u8) -> Result<Self, Self::Error> {
                Codec::try_from(u64::from(code))
            }
        }

        impl TryFrom<u16> for Codec {
            type Error = Error;

            fn try_from(code: u16) -> Result<Self, Self::Error> {
                Codec::try_from(u64::from(code))
            }
        }

        impl TryFrom<u32> for Codec {
            type Error = Error;

            fn try_from(code: u32) -> Result<Self, Self::Error> {
                Codec::try_from(u64::from(code))
            }
        }

        impl TryFrom<i8> for Codec {
            type Error = Error;

            fn try_from(code: i8) -> Result<Self, Self::Error> {
                if code < 0 {
                    return Err(Error::negative_value(i64::from(code)));
                }
                Codec::try_from(u64::try_from(code).expect("checked non-negative"))
            }
        }

        impl TryFrom<i16> for Codec {
            type Error = Error;

            fn try_from(code: i16) -> Result<Self, Self::Error> {
                if code < 0 {
                    return Err(Error::negative_value(i64::from(code)));
                }
                Codec::try_from(u64::try_from(code).expect("checked non-negative"))
            }
        }

        impl TryFrom<i32> for Codec {
            type Error = Error;

            fn try_from(code: i32) -> Result<Self, Self::Error> {
                if code < 0 {
                    return Err(Error::negative_value(i64::from(code)));
                }
                Codec::try_from(u64::try_from(code).expect("checked non-negative"))
            }
        }

        impl TryFrom<i64> for Codec {
            type Error = Error;

            fn try_from(code: i64) -> Result<Self, Self::Error> {
                if code < 0 {
                    return Err(Error::negative_value(code));
                }
                Codec::try_from(u64::try_from(code).expect("checked non-negative"))
            }
        }

        impl fmt::Debug for Codec {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "{} (0x{:x})", self.as_str(), self.code())
            }
        }

        impl fmt::Display for Codec {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "{}", self.as_str())
            }
        }

        impl Null for Codec {
            fn null() -> Self {
                Self::default()
            }

            fn is_null(&self) -> bool {
                *self == Self::null()
            }
        }

        impl Codec {
            /// Get the base code. NOTE: these are NOT varuint encoded
            #[inline]
            #[must_use]
            pub fn code(&self) -> u64 {
                (*self).into()
            }

            /// Convert a codec to &str
            #[inline]
            #[must_use]
            pub fn as_str(&self) -> &str {
                (*self).into()
            }

            /// Get the multicodec table tag of the codec: the tag column value
            /// of its `table.csv` row, for example `Tag::Multihash`. The table
            /// groups the rows under one tag so callers can select or reject a
            /// whole class of codecs.
            // The match arms render the tag of each row; same-tag rows repeat
            // the arm body by design, and the arms construct the deprecated
            // McEliece variants so their table rows keep working.
            #[allow(deprecated, clippy::match_same_arms)]
            #[inline]
            #[must_use]
            pub const fn tag(&self) -> Tag {
                match self {
                    $( Codec::$i => $t, )*
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default() {
        assert_eq!(Codec::Identity, Codec::default());
    }

    #[test]
    fn test_null() {
        let c1 = Codec::null();
        assert!(c1.is_null());
        let c2 = Codec::default();
        assert_eq!(c1, c2);
        assert!(c2.is_null());
    }

    #[test]
    fn test_to_code() {
        assert_eq!(0xED, Codec::Ed25519Pub.code());
    }

    #[test]
    fn test_from_code() {
        assert_eq!(Codec::Ed25519Pub, Codec::try_from(0xED).unwrap());
    }

    #[test]
    fn test_into_code() {
        assert_eq!(0xED_u64, <Codec as Into<u64>>::into(Codec::Ed25519Pub));
    }

    #[test]
    fn test_to_str() {
        assert_eq!("ed25519-pub", Codec::Ed25519Pub.as_str());
    }

    #[test]
    #[allow(deprecated)]
    fn test_mceliece_roundtrip() {
        // The McEliece variants are deprecated but stay compiled and decodable
        // so stored multicodec-tagged data keeps working.
        let codec = Codec::try_from(0x1220).unwrap();
        assert_eq!(Codec::Mceliece348864Pub, codec);
        assert_eq!("mceliece348864-pub", codec.as_str());
        assert_eq!(0x1220_u64, codec.code());
    }

    #[test]
    fn test_from_str() {
        assert_eq!(Codec::Ed25519Pub, Codec::try_from("ed25519-pub").unwrap());
    }

    #[test]
    #[cfg(feature = "multiformats")]
    fn test_encode_into() {
        let v: Vec<u8> = Codec::Ed25519Pub.into();
        assert_eq!(vec![0xED, 0x01], v);
    }

    #[test]
    fn test_debug_format() {
        assert_eq!(
            "ed25519-pub (0xed)".to_string(),
            format!("{:?}", Codec::Ed25519Pub)
        );
    }

    #[test]
    #[should_panic = "InvalidValue"]
    fn test_invalid_value() {
        Codec::try_from(0xDEAD_u64).unwrap();
    }

    #[test]
    #[should_panic = "InvalidName"]
    fn test_invalid_name() {
        Codec::try_from("move-zig").unwrap();
    }

    // `TryFrom<&[u8]>` must reject trailing bytes after the codec varint,
    // while `TryDecodeFrom` keeps returning the remaining slice.

    #[test]
    #[cfg(feature = "multiformats")]
    fn test_try_from_bytes_no_trailing_ok() {
        // A single-varint buffer with no trailing bytes is accepted.
        let encoded: Vec<u8> = Codec::Sha2256.into();
        let codec = Codec::try_from(encoded.as_slice()).expect("no trailing");
        assert_eq!(codec, Codec::Sha2256);
    }

    #[test]
    #[cfg(feature = "multiformats")]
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
    #[cfg(feature = "multiformats")]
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
    #[cfg(feature = "multiformats")]
    fn test_try_decode_from_still_returns_trailing() {
        // The TryDecodeFrom impl is unaffected: it returns the remaining
        // slice so callers can continue parsing a stream.
        let mut encoded: Vec<u8> = Codec::Ed25519Pub.into();
        encoded.extend_from_slice(&[0xAA, 0xBB]);

        let (codec, rest) = Codec::try_decode_from(&encoded).expect("decode");
        assert_eq!(codec, Codec::Ed25519Pub);
        assert_eq!(rest, &[0xAA, 0xBB]);
    }
}

include!(concat!(env!("OUT_DIR"), "/table_gen.rs"));
