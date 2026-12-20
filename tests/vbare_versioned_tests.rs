// SPDX-License-Identifier: MIT or Apache-2.0
//! The known-answer and rejection tests of the sealed VBARE form of a code.

use multi_codec::serde::vbare::{CodecVersioned, Versioned, codec_v1};
use vbare::Bytes;
use vbare::DecodeErrorKind;

#[test]
fn seals_the_code_as_the_version_header_and_the_varint() {
    // The sha2-512 code, 0x13, as one varint byte.
    let sealed = CodecVersioned::seal_to_vec(&0x13u64, 1).unwrap();
    assert_eq!(sealed, vec![0x01, 0x00, 0x13]);
    assert_eq!(CodecVersioned::sealed_len(&0x13u64), 3);

    // A code above one varint byte: the p256-mlkem768-pub code, 0x1233, as two bytes,
    // 0xb3 | 0x80 and 0x24.
    let sealed_wide = CodecVersioned::seal_to_vec(&0x1233u64, 1).unwrap();
    assert_eq!(sealed_wide, vec![0x01, 0x00, 0xB3, 0x24]);
}

#[test]
fn decodes_the_sealed_bytes_back_to_the_code() {
    let decoded = CodecVersioned::decode(Bytes::from_static(&[0x01, 0x00, 0x13])).unwrap();
    assert_eq!(decoded, 0x13u64);
    let decoded_wide =
        CodecVersioned::decode(Bytes::from_static(&[0x01, 0x00, 0xB3, 0x24])).unwrap();
    assert_eq!(decoded_wide, 0x1233u64);
}

#[test]
fn rejects_a_truncated_input() {
    let empty = CodecVersioned::decode(Bytes::new()).unwrap_err();
    assert_eq!(empty.kind(), DecodeErrorKind::Truncated);
    let header_only = CodecVersioned::decode(Bytes::from_static(&[0x01])).unwrap_err();
    assert_eq!(header_only.kind(), DecodeErrorKind::Truncated);
}

#[test]
fn rejects_an_unsupported_version() {
    for header in [[0x00u8, 0x00], [0x02u8, 0x00], [0xFFu8, 0x01]] {
        let mut payload = Vec::from(header);
        payload.push(0x13);
        let error = CodecVersioned::decode(Bytes::from(payload)).unwrap_err();
        assert_eq!(error.kind(), DecodeErrorKind::UnsupportedVersion);
    }
}

#[test]
fn rejects_trailing_bytes() {
    let error = CodecVersioned::decode(Bytes::from_static(&[0x01, 0x00, 0x13, 0x00])).unwrap_err();
    assert_eq!(error.kind(), DecodeErrorKind::TrailingBytes);
}

#[test]
fn rejects_a_non_shortest_varint() {
    // Two bytes for a value of one byte, 19: the varint is not in its shortest form.
    let error = CodecVersioned::decode(Bytes::from_static(&[0x01, 0x00, 0x93, 0x00])).unwrap_err();
    assert_eq!(error.kind(), DecodeErrorKind::NonCanonicalVarint);

    // The same rule without the envelope, straight from the runtime.
    let direct =
        vbare::decode::<codec_v1::CodecWire>(&Bytes::from_static(&[0x93, 0x00])).unwrap_err();
    assert_eq!(direct.kind(), DecodeErrorKind::NonCanonicalVarint);
}

#[test]
fn rejects_a_varint_above_64_bits() {
    // Nine continuation groups and a final group above 1, which needs more than 64 bits.
    let mut payload = vec![0x01, 0x00];
    payload.extend(std::iter::repeat_n(0xFF, 9));
    payload.push(0x02);
    let error = CodecVersioned::decode(Bytes::from(payload)).unwrap_err();
    assert_eq!(error.kind(), DecodeErrorKind::VarintOverflow);

    // The same rule without the envelope, straight from the runtime.
    let mut body = vec![0xFF; 9];
    body.push(0x02);
    let direct = vbare::decode::<codec_v1::CodecWire>(&Bytes::from(body)).unwrap_err();
    assert_eq!(direct.kind(), DecodeErrorKind::VarintOverflow);
}

#[test]
fn rejects_a_seal_at_an_unsupported_version() {
    let error = CodecVersioned::seal_to_vec(&0x13u64, 0).unwrap_err();
    assert!(matches!(error, vbare::EncodeError::UnsupportedVersion(0)));
    let error = CodecVersioned::seal_to_vec(&0x13u64, 2).unwrap_err();
    assert!(matches!(error, vbare::EncodeError::UnsupportedVersion(2)));
}
