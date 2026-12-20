// SPDX-License-Identifier: MIT or Apache-2.0
//! The versioned envelopes of the `codec` schema: one enum with one variant per schema version.

use bytes::Bytes;
use vbare::{DecodeError, DecodeErrorKind, EncodeError, Sink, Versioned, Wire};

use crate::codec_v1;

/// The length of the little-endian version header of the sealed framing.
const HEADER_LEN: usize = 2;

/// The top-level `codec` value, at one schema version.
///
/// The value is the code itself: [`codec_v1::Codec`] is the BARE `uint` of the `v1.bare` schema.
/// The sealed framing and the rejection rules come from the [`Versioned`] trait.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CodecVersioned {
    /// The code, as the `v1.bare` schema writes it.
    V1(codec_v1::Codec),
}

impl Versioned for CodecVersioned {
    type Latest = codec_v1::Codec;

    /// The newest schema version, `v1.bare`.
    const LATEST: u16 = 1;

    fn wrap_latest(latest: Self::Latest) -> Self {
        Self::V1(latest)
    }

    fn unwrap_latest(self) -> Result<Self::Latest, anyhow::Error> {
        match self {
            Self::V1(body) => Ok(body),
        }
    }

    /// Nothing precedes version 1, so no older body decodes.
    fn decode_version(version: u16, _body: Bytes) -> Result<Self, DecodeError> {
        Err(DecodeError::with_detail(
            DecodeErrorKind::UnsupportedVersion,
            0,
            format!("version {version}, latest is {}", Self::LATEST),
        ))
    }

    /// Nothing precedes version 1, so no older body encodes.
    fn encode_version<S: Sink>(&self, version: u16, _out: &mut S) -> Result<(), EncodeError> {
        Err(EncodeError::UnsupportedVersion(version))
    }

    /// Decodes a body at `version`, with no header.
    ///
    /// The runtime `Body` of `u64` would move the value through `wire::U64`, the fixed 8-byte
    /// form. The schema holds the code as a BARE `uint`, so this implementation decodes the body
    /// through the generated `wire::Uint` marker of [`codec_v1::CodecWire`], the varint form.
    fn decode_body(body: Bytes, version: u16) -> Result<Self::Latest, DecodeError> {
        if version != Self::LATEST {
            return Err(DecodeError::with_detail(
                DecodeErrorKind::UnsupportedVersion,
                0,
                format!("version {version}, latest is {}", Self::LATEST),
            ));
        }
        vbare::decode::<codec_v1::CodecWire>(&body)
    }

    /// Encodes the value at `version`, with no header.
    ///
    /// See [`decode_body`](Versioned::decode_body) for why the body goes through the varint
    /// marker.
    fn encode_body<S: Sink>(
        value: &Self::Latest,
        version: u16,
        out: &mut S,
    ) -> Result<(), EncodeError> {
        if version != Self::LATEST {
            return Err(EncodeError::UnsupportedVersion(version));
        }
        <codec_v1::CodecWire as Wire>::encode(value, out);
        Ok(())
    }

    /// Writes the version header and the value at `version`.
    ///
    /// See [`decode_body`](Versioned::decode_body) for why the body goes through the varint
    /// marker.
    fn seal<S: Sink>(value: &Self::Latest, version: u16, out: &mut S) -> Result<(), EncodeError> {
        if version != Self::LATEST {
            return Err(EncodeError::UnsupportedVersion(version));
        }
        out.put_u16_le(version);
        <codec_v1::CodecWire as Wire>::encode(value, out);
        Ok(())
    }

    /// The exact length of the sealed form of `value` at the latest version: the header plus the
    /// varint of the code.
    fn sealed_len(value: &Self::Latest) -> usize {
        HEADER_LEN + <codec_v1::CodecWire as Wire>::encoded_len(value)
    }
}
