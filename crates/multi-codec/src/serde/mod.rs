// SPDX-License-Identifier: MIT or Apache-2.0
//! Serde (de)serialization for [`crate::prelude::Codec`]
mod de;
mod ser;

#[cfg(test)]
mod tests {
    use crate::prelude::Codec;
    use multi_trait::Null;
    use serde::{Deserialize, Serialize};
    use serde_test::{Configure, Token, assert_tokens};

    /// Serialize a value to CBOR bytes using `ciborium` (replaces the
    /// unmaintained `serde_cbor` dev-dependency).
    fn cbor_to_vec<T: Serialize>(value: &T) -> Vec<u8> {
        let mut buf = Vec::new();
        ciborium::into_writer(value, &mut buf).expect("CBOR serialize");
        buf
    }

    #[test]
    fn test_serde_binary() {
        let c = Codec::Ed25519Pub;
        assert_tokens(&c.compact(), &[Token::BorrowedBytes(&[0xED, 0x01])]);
    }

    #[test]
    fn test_serde_readable() {
        let c = Codec::Ed25519Pub;
        assert_tokens(&c.readable(), &[Token::BorrowedStr("ed25519-pub")]);
    }

    #[test]
    fn test_null_serde_compact() {
        let c = Codec::null();
        assert_tokens(&c.compact(), &[Token::BorrowedBytes(&[0x00])]);
    }

    #[test]
    fn test_null_serde_readable() {
        let c = Codec::null();
        assert_tokens(&c.readable(), &[Token::BorrowedStr("identity")]);
    }

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    struct Wrapper {
        v: Codec,
    }

    #[test]
    fn test_serde_macros() {
        let w1 = Wrapper {
            v: Codec::Ed25519Pub,
        };
        let b = cbor_to_vec(&w1);
        let w2 = ciborium::from_reader(b.as_slice()).unwrap();
        assert_eq!(w1, w2);
        let s = serde_json::to_string_pretty(&w1).unwrap();
        println!("{s}");
        let w3 = serde_json::from_str(&s).unwrap();
        assert_eq!(w1, w3);
    }

    #[test]
    fn test_cbor_reader_writer() {
        let w1 = Wrapper {
            v: Codec::Ed25519Pub,
        };

        let mut b: Vec<u8> = Vec::new();
        ciborium::into_writer(&w1, &mut b).unwrap();
        let w2: Wrapper = ciborium::from_reader(b.as_slice()).unwrap();
        assert_eq!(w1, w2);
    }

    #[test]
    fn test_json_reader_writer() {
        let w1 = Wrapper {
            v: Codec::Ed25519Pub,
        };

        let mut b: Vec<u8> = Vec::new();
        serde_json::to_writer(&mut b, &w1).unwrap();
        let w2: Wrapper = serde_json::from_reader(b.as_slice()).unwrap();
        assert_eq!(w1, w2);
    }

    /// Human-readable formats still accept the varint bytes written as a
    /// sequence, not only the codec name that `Serialize` writes.
    #[test]
    fn test_json_varint_sequence() {
        let c: Codec = serde_json::from_str("[237, 1]").unwrap();
        assert_eq!(c, Codec::Ed25519Pub);
    }

    /// Minimal stand-in for a non-self-describing binary format such as
    /// `postcard`. Real non-self-describing deserializers reject
    /// `deserialize_any` (`postcard`'s own error message is "Serde
    /// Deserializer hint types are not fully supported through
    /// `DeserializeAny`") because their wire format carries no type tag to
    /// dispatch on; they only support the specific hinted `deserialize_*`
    /// call that matches what was written. `postcard` is not a
    /// dev-dependency of this crate, so this module reproduces that exact
    /// failure mode without adding one.
    mod non_self_describing {
        use serde::de::{self, Visitor};
        use std::fmt;

        #[derive(Debug)]
        pub struct Error(String);

        impl fmt::Display for Error {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl std::error::Error for Error {}

        impl de::Error for Error {
            fn custom<T: fmt::Display>(msg: T) -> Self {
                Self(msg.to_string())
            }
        }

        /// Deserializer over a raw byte buffer that only implements the
        /// hinted `deserialize_bytes` call, exactly like `postcard`.
        pub struct BytesDeserializer<'de>(pub &'de [u8]);

        impl<'de> de::Deserializer<'de> for BytesDeserializer<'de> {
            type Error = Error;

            fn is_human_readable(&self) -> bool {
                false
            }

            fn deserialize_any<V>(self, _visitor: V) -> Result<V::Value, Self::Error>
            where
                V: Visitor<'de>,
            {
                Err(Error(
                    "Serde Deserializer hint types are not fully supported \
                     through DeserializeAny"
                        .to_string(),
                ))
            }

            fn deserialize_bytes<V>(self, visitor: V) -> Result<V::Value, Self::Error>
            where
                V: Visitor<'de>,
            {
                visitor.visit_borrowed_bytes(self.0)
            }

            serde::forward_to_deserialize_any! {
                bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str
                string byte_buf option unit unit_struct newtype_struct seq
                tuple tuple_struct map struct enum identifier ignored_any
            }
        }
    }

    /// Regression test: `Codec::deserialize` used to call
    /// `deserializer.deserialize_any(..)` unconditionally, which
    /// non-self-describing formats like `postcard` reject outright. This
    /// round-trips a `Codec` through a minimal non-self-describing
    /// `Deserializer` (see `non_self_describing` above) that only supports
    /// the hinted `deserialize_bytes` call, matching what `Codec`'s
    /// `Serialize` impl writes for non-human-readable formats.
    #[test]
    fn test_serde_non_self_describing_round_trip() {
        let c = Codec::Ed25519Pub;
        let bytes: Vec<u8> = c.into();
        let decoded = Codec::deserialize(non_self_describing::BytesDeserializer(&bytes))
            .expect("Codec should deserialize from a non-self-describing byte format");
        assert_eq!(c, decoded);
    }
}
