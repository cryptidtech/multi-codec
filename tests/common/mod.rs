// SPDX-License-Identifier: MIT or Apache-2.0
//! Helpers shared by the binary serde test passes

use serde::Serialize;

/// Serialize a value to CBOR bytes with `ciborium`
pub fn cbor_to_vec<T: Serialize>(value: &T) -> Vec<u8> {
    let mut buf = Vec::new();
    ciborium::into_writer(value, &mut buf).expect("CBOR serialize");
    buf
}

/// Minimal stand-in for a non-self-describing binary format such as
/// `postcard`. Real non-self-describing deserializers reject
/// `deserialize_any` (`postcard`'s own error message is "Serde Deserializer
/// hint types are not fully supported through `DeserializeAny`") because
/// their wire format carries no type tag to dispatch on; they only support
/// the specific hinted `deserialize_*` call that matches what was written.
/// `postcard` is not a dev-dependency of this crate, so this module
/// reproduces that exact failure mode without adding one.
pub mod non_self_describing {
    use serde::de::{self, Visitor};
    use std::fmt;

    /// The error of [`BytesDeserializer`]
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

    /// Deserializer over a raw byte buffer that only implements the hinted
    /// `deserialize_bytes` call, exactly like `postcard`.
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
