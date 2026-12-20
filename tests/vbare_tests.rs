// SPDX-License-Identifier: MIT or Apache-2.0
//! Known-answer and rejection tests for the sealed VBARE form of `Codec`
//!
//! The known answers pin the sealed bytes: the two-byte little-endian schema
//! version `1`, and then the BARE `uint` varint of the code. The rejections
//! pin the framing rules: a truncated input, trailing bytes, a varint that is
//! not in its shortest form, a varint above 64 bits, an unknown version, and
//! an unknown code.

use multi_codec::{Codec, Error};

#[test]
fn sha2_512_seals_as_the_known_answer() {
    let codec = Codec::Sha2512;
    assert_eq!(codec.seal(), vec![0x01, 0x00, 0x13]);
    assert_eq!(Codec::open(&[0x01, 0x00, 0x13]).ok(), Some(codec));
}

#[test]
fn two_octet_code_seals_as_the_known_answer() {
    // p256-mlkem768-pub, 0x1233: two varint bytes, 0xB3 then 0x24
    let codec = Codec::P256Mlkem768Pub;
    assert_eq!(codec.code(), 0x12_33);
    assert_eq!(codec.seal(), vec![0x01, 0x00, 0xB3, 0x24]);
    assert_eq!(Codec::open(&[0x01, 0x00, 0xB3, 0x24]).ok(), Some(codec));
}

#[test]
fn three_octet_code_seals_as_the_known_answer() {
    // sm3-256, 0x534d: three varint bytes, 0xCD 0xA6 0x01
    let codec = Codec::try_from("sm3-256").expect("sm3-256 is a row of the table");
    assert_eq!(codec.code(), 0x53_4d);
    assert_eq!(codec.seal(), vec![0x01, 0x00, 0xCD, 0xA6, 0x01]);
    assert_eq!(
        Codec::open(&[0x01, 0x00, 0xCD, 0xA6, 0x01]).ok(),
        Some(codec)
    );
}

#[test]
fn seal_matches_the_versioned_envelope() {
    use multi_codec::serde::vbare::{CodecVersioned, SCHEMA_VERSION, Versioned};

    const CODES: &[u64] = &[
        0x00, 0x01, 0x12, 0x13, 0x12_33, 0x53_4d, 0xd0_4018, 0xd0_4024,
    ];
    for &code in CODES {
        let codec = Codec::try_from(code).expect("code is a row of the table");
        let envelope =
            CodecVersioned::seal_to_vec(&code, SCHEMA_VERSION).expect("the uint never fails");
        assert_eq!(codec.seal(), envelope, "code 0x{code:x}");
    }
}

#[test]
fn the_wire_type_is_the_code() {
    use multi_codec::serde::vbare::codec_v1;

    // The wire type `codec_v1::Codec` is an alias of `u64`, so the existing
    // `From<Codec> for u64` is the conversion to the wire type and
    // `TryFrom<u64> for Codec` is the conversion from it.
    let wire: codec_v1::Codec = Codec::Sha2512.into();
    assert_eq!(wire, 0x13_u64);
    assert_eq!(Codec::try_from(wire).ok(), Some(Codec::Sha2512));

    let unknown = codec_v1::Codec::from(u64::MAX);
    assert!(matches!(
        Codec::try_from(unknown),
        Err(Error::InvalidValue { .. })
    ));
}

#[test]
fn open_rejects_a_truncated_input() {
    assert!(matches!(Codec::open(&[]), Err(Error::Wire(_))));
    assert!(matches!(Codec::open(&[0x01]), Err(Error::Wire(_))));
    assert!(matches!(Codec::open(&[0x01, 0x00]), Err(Error::Wire(_))));
}

#[test]
fn open_rejects_trailing_bytes() {
    assert!(matches!(
        Codec::open(&[0x01, 0x00, 0x13, 0x00]),
        Err(Error::Wire(_))
    ));
}

#[test]
fn open_rejects_an_unknown_version() {
    // Version 0 is below the first schema version
    assert!(matches!(
        Codec::open(&[0x00, 0x00, 0x13]),
        Err(Error::Wire(_))
    ));
    // Version 2 is above LATEST = 1
    assert!(matches!(
        Codec::open(&[0x02, 0x00, 0x13]),
        Err(Error::Wire(_))
    ));
}

#[test]
fn open_rejects_a_non_shortest_uint() {
    // 0x93 0x00 carries the value 0x13 in two bytes: not the shortest form
    assert!(matches!(
        Codec::open(&[0x01, 0x00, 0x93, 0x00]),
        Err(Error::Wire(_))
    ));
}

#[test]
fn open_rejects_a_uint_above_64_bits() {
    // Nine continuation bytes and a low final byte above 0x01: above 64 bits
    let mut bytes = vec![0x01, 0x00];
    bytes.extend([0xFF; 9]);
    bytes.push(0x02);
    assert!(matches!(Codec::open(&bytes), Err(Error::Wire(_))));
}

#[test]
fn open_rejects_an_unknown_code() {
    // u64::MAX is the shortest form of itself in ten bytes, but no table row
    let mut bytes = vec![0x01, 0x00];
    bytes.extend([0xFF; 9]);
    bytes.push(0x01);
    assert!(matches!(
        Codec::open(&bytes),
        Err(Error::InvalidValue { .. })
    ));
}

#[cfg(feature = "multiformats")]
#[test]
fn each_table_code_seals_to_its_varint_bytes() {
    const TABLE: &str = include_str!("../table.csv");
    let mut checked = 0_usize;
    for line in TABLE.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        let mut fields = line.splitn(5, ',');
        let name = fields.next().expect("name column").trim();
        let code = fields.nth(1).expect("code column").trim();
        let code = u64::from_str_radix(code.trim_start_matches("0x"), 16)
            .expect("code column parses as hex");

        let codec = Codec::try_from(name).expect("name is a row of the table");
        assert_eq!(codec.code(), code);
        let varint = Vec::from(codec);
        let sealed = codec.seal();
        assert_eq!(sealed.len(), varint.len() + 2, "length of {name}");
        assert_eq!(&sealed[2..], &varint[..], "bytes of {name}");
        assert_eq!(Codec::open(&sealed).ok(), Some(codec), "open of {name}");
        checked += 1;
    }
    assert_eq!(checked, 902);
}
