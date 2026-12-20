// SPDX-License-Identifier: MIT or Apache-2.0
//! The binary serde pass of the multiformats wire form
//!
//! Binary serde formats carry the codec as its unsigned varint bytes. This
//! target needs the `serde` and `multiformats` features.

mod common;

use common::{cbor_to_vec, non_self_describing::BytesDeserializer};
use multi_codec::Codec;
use multi_trait::Null;
use proptest::prelude::*;
use serde::{Deserialize, Serialize};
use serde_test::{Configure, Token, assert_tokens};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Wrapper {
    v: Codec,
}

#[test]
fn test_serde_binary_tokens() {
    let c = Codec::Ed25519Pub;
    assert_tokens(&c.compact(), &[Token::BorrowedBytes(&[0xED, 0x01])]);
}

#[test]
fn test_null_serde_compact() {
    let c = Codec::null();
    assert_tokens(&c.compact(), &[Token::BorrowedBytes(&[0x00])]);
}

#[test]
fn test_cbor_carries_the_varint_bytes() {
    // CBOR byte string of two bytes (0x42), then the varint ED 01
    assert_eq!(cbor_to_vec(&Codec::Ed25519Pub), vec![0x42, 0xED, 0x01]);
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
fn test_cbor_identity_and_various_codecs() {
    for codec in [Codec::Identity, Codec::Sha2256, Codec::Ed25519Pub] {
        let bytes = cbor_to_vec(&codec);
        let decoded: Codec = ciborium::from_reader(bytes.as_slice()).unwrap();
        assert_eq!(decoded, codec);
    }
}

#[test]
fn test_cbor_array_of_varint_bytes() {
    // An array of byte values is the varint written as a sequence
    let value = ciborium::Value::Array(vec![0xEDu8.into(), 0x01u8.into()]);
    let bytes = cbor_to_vec(&value);
    let decoded: Codec = ciborium::from_reader(bytes.as_slice()).unwrap();
    assert_eq!(decoded, Codec::Ed25519Pub);
}

#[test]
fn test_cbor_codec_in_struct() {
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct CryptoOperation {
        algorithm: Codec,
        key_id: u64,
        data: Vec<u8>,
    }

    let op = CryptoOperation {
        algorithm: Codec::Ed25519Pub,
        key_id: 42,
        data: vec![1, 2, 3, 4, 5],
    };

    let bytes = cbor_to_vec(&op);
    let decoded: CryptoOperation = ciborium::from_reader(bytes.as_slice()).unwrap();
    assert_eq!(decoded, op);
}

#[test]
fn test_cbor_codec_in_nested_struct() {
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Inner {
        hash_algorithm: Codec,
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Outer {
        signature_algorithm: Codec,
        hash_config: Inner,
    }

    let config = Outer {
        signature_algorithm: Codec::Ed25519Pub,
        hash_config: Inner {
            hash_algorithm: Codec::Sha2256,
        },
    };

    let bytes = cbor_to_vec(&config);
    let decoded: Outer = ciborium::from_reader(bytes.as_slice()).unwrap();
    assert_eq!(decoded, config);
}

#[test]
fn test_cbor_rejects_trailing_varint_bytes() {
    let value = ciborium::Value::Bytes(vec![0xED, 0x01, 0x00]);
    let bytes = cbor_to_vec(&value);
    assert!(ciborium::from_reader::<Codec, _>(bytes.as_slice()).is_err());
}

/// Regression test: `Codec::deserialize` used to call
/// `deserializer.deserialize_any(..)` unconditionally, which
/// non-self-describing formats like `postcard` reject outright. This
/// round-trips a `Codec` through a minimal non-self-describing
/// `Deserializer` that only supports the hinted `deserialize_bytes` call,
/// matching what `Codec`'s `Serialize` impl writes for non-human-readable
/// formats.
#[test]
fn test_serde_non_self_describing_round_trip() {
    let c = Codec::Ed25519Pub;
    let bytes: Vec<u8> = c.into();
    let decoded = Codec::deserialize(BytesDeserializer(&bytes))
        .expect("Codec should deserialize from a non-self-describing byte format");
    assert_eq!(c, decoded);
}

proptest! {
    /// Property: CBOR serialization round trips every table code
    #[test]
    fn test_cbor_roundtrip(code in 0u64..=0x0FFF_FFFF) {
        if let Ok(codec) = Codec::try_from(code) {
            let bytes = cbor_to_vec(&codec);
            let decoded: Codec = ciborium::from_reader(bytes.as_slice()).unwrap();
            prop_assert_eq!(codec, decoded);
        }
    }
}
