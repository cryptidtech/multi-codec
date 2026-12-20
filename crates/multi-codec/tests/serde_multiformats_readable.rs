// SPDX-License-Identifier: MIT or Apache-2.0
//! The human-readable serde pass of the multiformats wire form
//!
//! Human-readable serde formats carry the codec name. They also accept the
//! unsigned varint bytes written as a sequence. This target needs the
//! `serde` and `multiformats` features.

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
fn test_serde_readable_tokens() {
    let c = Codec::Ed25519Pub;
    assert_tokens(&c.readable(), &[Token::BorrowedStr("ed25519-pub")]);
}

#[test]
fn test_null_serde_readable() {
    let c = Codec::null();
    assert_tokens(&c.readable(), &[Token::BorrowedStr("identity")]);
}

#[test]
fn test_json_identity() {
    let json = serde_json::to_string(&Codec::Identity).unwrap();
    assert_eq!(json, "\"identity\"");
    let decoded: Codec = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, Codec::Identity);
}

#[test]
fn test_json_various_codecs() {
    for codec in [Codec::Identity, Codec::Sha2256, Codec::Ed25519Pub] {
        let json = serde_json::to_string(&codec).unwrap();
        let decoded: Codec = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, codec);
    }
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

#[test]
fn test_json_codec_in_struct() {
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

    let json = serde_json::to_string(&op).unwrap();
    let decoded: CryptoOperation = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, op);
    assert_eq!(decoded.algorithm.code(), 0xED);
}

#[test]
fn test_json_codec_in_nested_struct() {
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

    let json = serde_json::to_string(&config).unwrap();
    let decoded: Outer = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, config);
}

/// Test that serde deserialization respects size limits
#[test]
fn test_serde_dos_protection() {
    use serde_json::json;

    // Create a JSON array with excessive number of bytes
    let malicious_json = json!({
        "v": [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
              0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
    });

    let result: Result<Wrapper, _> = serde_json::from_value(malicious_json);
    assert!(result.is_err(), "Should reject oversized varint in serde");
}

proptest! {
    /// Property: JSON serialization round trips every table code
    #[test]
    fn test_json_roundtrip(code in 0u64..=0x0FFF_FFFF) {
        if let Ok(codec) = Codec::try_from(code) {
            let json = serde_json::to_string(&codec).unwrap();
            let decoded: Codec = serde_json::from_str(&json).unwrap();
            prop_assert_eq!(codec, decoded);
        }
    }
}
