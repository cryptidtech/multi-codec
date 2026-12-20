// SPDX-License-Identifier: MIT or Apache-2.0
use ::serde::ser;

use super::wire;
use crate::Codec;

/// Serialize instances of [`crate::prelude::Codec`]: the codec name in
/// human-readable formats, the bytes of the build's wire form in binary
/// formats
impl ser::Serialize for Codec {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ser::Serializer,
    {
        if serializer.is_human_readable() {
            serializer.serialize_str(self.as_str())
        } else {
            serializer.serialize_bytes(wire::to_wire(*self).as_ref())
        }
    }
}
