// SPDX-License-Identifier: MIT or Apache-2.0
//! The serde pass of the sealed VBARE wire form
//!
//! Binary serde formats carry the codec as its sealed VBARE bytes: the
//! two-byte little-endian schema version, then the BARE `uint` varint of the
//! code. Human-readable formats carry the codec name, and also accept the
//! sealed bytes written as a sequence. This target needs the `serde` and
//! `vbare` features.

mod common;

use common::{cbor_to_vec, non_self_describing::BytesDeserializer};
use multi_codec::Codec;
use proptest::prelude::*;
use serde::{Deserialize, Serialize};
use serde_test::{Configure, Token, assert_tokens};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Wrapper {
    v: Codec,
}

// binary

#[test]
fn test_serde_binary_tokens() {
    let c = Codec::Ed25519Pub;
    assert_tokens(
        &c.compact(),
        &[Token::BorrowedBytes(&[0x01, 0x00, 0xED, 0x01])],
    );
}

#[test]
fn test_identity_serde_compact() {
    assert_tokens(
        &Codec::Identity.compact(),
        &[Token::BorrowedBytes(&[0x01, 0x00, 0x00])],
    );
}

#[test]
fn test_cbor_carries_the_sealed_bytes() {
    // CBOR byte string of three bytes (0x43), then the sealed sha2-512
    assert_eq!(cbor_to_vec(&Codec::Sha2512), vec![0x43, 0x01, 0x00, 0x13]);
}

#[test]
fn test_cbor_round_trip() {
    for codec in [
        Codec::Identity,
        Codec::Sha2512,
        Codec::P256Mlkem768Pub,
        Codec::Ed25519Pub,
    ] {
        let w1 = Wrapper { v: codec };
        let bytes = cbor_to_vec(&w1);
        let w2: Wrapper = ciborium::from_reader(bytes.as_slice()).unwrap();
        assert_eq!(w1, w2);
    }
}

#[test]
fn test_cbor_array_of_sealed_bytes() {
    let value = ciborium::Value::Array(vec![0x01u8.into(), 0x00u8.into(), 0x13u8.into()]);
    let bytes = cbor_to_vec(&value);
    let decoded: Codec = ciborium::from_reader(bytes.as_slice()).unwrap();
    assert_eq!(decoded, Codec::Sha2512);
}

#[test]
fn test_cbor_rejects_the_bare_varint() {
    // The varint without the schema version header is truncated input
    let value = ciborium::Value::Bytes(vec![0x13]);
    let bytes = cbor_to_vec(&value);
    assert!(ciborium::from_reader::<Codec, _>(bytes.as_slice()).is_err());
}

#[test]
fn test_cbor_rejects_an_unknown_version() {
    let value = ciborium::Value::Bytes(vec![0x02, 0x00, 0x13]);
    let bytes = cbor_to_vec(&value);
    assert!(ciborium::from_reader::<Codec, _>(bytes.as_slice()).is_err());
}

#[test]
fn test_serde_non_self_describing_round_trip() {
    let c = Codec::Ed25519Pub;
    let sealed = c.seal();
    let decoded = Codec::deserialize(BytesDeserializer(&sealed))
        .expect("Codec should deserialize from a non-self-describing byte format");
    assert_eq!(c, decoded);
}

// human readable

#[test]
fn test_serde_readable_tokens() {
    assert_tokens(
        &Codec::Ed25519Pub.readable(),
        &[Token::BorrowedStr("ed25519-pub")],
    );
}

#[test]
fn test_json_round_trip() {
    let w1 = Wrapper {
        v: Codec::Ed25519Pub,
    };
    let json = serde_json::to_string(&w1).unwrap();
    assert_eq!(json, r#"{"v":"ed25519-pub"}"#);
    let w2: Wrapper = serde_json::from_str(&json).unwrap();
    assert_eq!(w1, w2);
}

#[test]
fn test_json_sealed_sequence() {
    let c: Codec = serde_json::from_str("[1, 0, 19]").unwrap();
    assert_eq!(c, Codec::Sha2512);
}

#[test]
fn test_serde_dos_protection() {
    // One byte past the longest sealed message: the header and ten varint
    // bytes
    let json = format!("[1, 0{}]", ", 255".repeat(11));
    assert!(serde_json::from_str::<Codec>(&json).is_err());
}

proptest! {
    /// Property: CBOR and JSON serialization round trip every table code
    #[test]
    fn test_roundtrip(code in 0u64..=0x0FFF_FFFF) {
        if let Ok(codec) = Codec::try_from(code) {
            let bytes = cbor_to_vec(&codec);
            let decoded: Codec = ciborium::from_reader(bytes.as_slice()).unwrap();
            prop_assert_eq!(codec, decoded);

            let json = serde_json::to_string(&codec).unwrap();
            let decoded: Codec = serde_json::from_str(&json).unwrap();
            prop_assert_eq!(codec, decoded);
        }
    }
}
