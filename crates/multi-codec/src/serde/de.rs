// SPDX-License-Identifier: MIT or Apache-2.0
use ::serde::{Deserialize, Deserializer, de};
#[cfg(not(feature = "std"))]
use alloc::string::ToString;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;
use core::fmt;

use super::wire;
use crate::Codec;

/// Deserialize instances of [`crate::prelude::Codec`] from the codec name or
/// from the bytes of the build's wire form
impl<'de> Deserialize<'de> for Codec {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CodecVisitor;

        impl<'de> de::Visitor<'de> for CodecVisitor {
            type Value = Codec;

            fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                write!(
                    fmt,
                    "borrowed str, str, String, borrowed byte array, byte buf, bytes, or sequence"
                )
            }

            // human readable

            // shortest lifetime
            #[inline]
            fn visit_borrowed_str<E>(self, s: &'de str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Self::Value::try_from(s).map_err(|e| de::Error::custom(e.to_string()))
            }

            // longest lifetime
            #[inline]
            fn visit_str<E>(self, s: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Self::Value::try_from(s).map_err(|e| de::Error::custom(e.to_string()))
            }

            // binary

            // shortest lifetime
            #[inline]
            fn visit_borrowed_bytes<E>(self, b: &'de [u8]) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                wire::from_wire(b).map_err(|e| de::Error::custom(e.to_string()))
            }

            // longest lifetime
            #[inline]
            fn visit_bytes<E>(self, b: &[u8]) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                wire::from_wire(b).map_err(|e| de::Error::custom(e.to_string()))
            }

            // binary / human readable

            // this typically only happens when there are bytes serialized into
            // a human readable format.
            #[inline]
            fn visit_seq<S>(self, mut seq: S) -> Result<Self::Value, S::Error>
            where
                S: de::SeqAccess<'de>,
            {
                let mut v = Vec::with_capacity(wire::MAX_WIRE_LEN.min(8));
                while let Some(b) = seq.next_element()? {
                    if v.len() >= wire::MAX_WIRE_LEN {
                        return Err(de::Error::custom(format_args!(
                            "wire bytes exceed the maximum length of {} bytes",
                            wire::MAX_WIRE_LEN
                        )));
                    }
                    v.push(b);
                }
                wire::from_wire(v.as_slice()).map_err(|e| de::Error::custom(e.to_string()))
            }
        }

        // Human-readable formats are self-describing, so `deserialize_any`
        // accepts both the codec name and the wire bytes written as a
        // sequence. Binary formats can be non-self-describing (postcard),
        // so they get the hinted call that matches what `Serialize` writes.
        if deserializer.is_human_readable() {
            deserializer.deserialize_any(CodecVisitor)
        } else {
            deserializer.deserialize_bytes(CodecVisitor)
        }
    }
}
