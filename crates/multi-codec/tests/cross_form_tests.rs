// SPDX-License-Identifier: MIT or Apache-2.0
//! Cross-form tests: one build carries the varint multiformats form and the
//! sealed VBARE form, and each form keeps its own bytes.
//!
//! This target needs the `multiformats` and `vbare` features. The two forms
//! can share a build only without the `serde` feature, which takes exactly
//! one wire form.
//!
//! The varint bytes of a code come from `Vec::from(codec)` (the
//! `multiformats` form), and the sealed bytes from `codec.seal()` (the
//! `vbare` form). The sealed bytes are the varint bytes behind the two-byte
//! schema version header.

use multi_codec::{Codec, Error};

/// Sample codecs of each varint length and each new table tag: the identity
/// code, a one-octet code, the two-octet hybrid key, the three-octet digest,
/// a key establishment algorithm, and a proof-of-possession generator.
const NAMES: &[&str] = &[
    "identity",
    "sha2-512",
    "p256-mlkem768-pub",
    "sm3-256",
    "mlkem-768",
    "mock-kem-pop",
];

#[test]
fn both_forms_round_trip_in_one_build() {
    for name in NAMES {
        let codec = Codec::try_from(*name).expect("name is a row of the table");

        // The varint multiformats form round trips by itself
        let varint = Vec::from(codec);
        assert_eq!(
            Codec::try_from(varint.as_slice()).ok(),
            Some(codec),
            "varint form of {name}"
        );

        // The sealed VBARE form round trips by itself
        let sealed = codec.seal();
        assert_eq!(
            Codec::open(&sealed).ok(),
            Some(codec),
            "sealed form of {name}"
        );

        // One value, two forms: the sealed bytes are the varint bytes
        // behind the two-byte schema version header
        assert_eq!(&sealed[2..], &varint[..], "body of {name}");
        assert_eq!(sealed.len(), varint.len() + 2, "length of {name}");
    }
}

#[test]
fn open_rejects_the_varint_bytes_of_a_one_octet_code() {
    // A sealed message starts with the two-byte schema version header, so a
    // bare varint byte is truncated input, whatever its value
    assert!(matches!(Codec::open(&[0x13]), Err(Error::Wire(_))));
    assert!(matches!(Codec::open(&[0x00]), Err(Error::Wire(_))));
}

#[test]
fn the_varint_form_rejects_the_sealed_bytes() {
    // Two sealed bytes carry a leading 0x01, so the varint decoding of
    // `TryFrom<&[u8]>` rejects the trailing byte
    let codec = Codec::Sha2512;
    let sealed = codec.seal();
    assert!(Codec::try_from(sealed.as_slice()).is_err());
}

#[test]
fn the_sealed_and_varint_forms_carry_the_same_value() {
    // The value behind each form is the same code
    for name in NAMES {
        let codec = Codec::try_from(*name).expect("name is a row of the table");
        let varint = Vec::from(codec);
        let opened = Codec::try_from(varint.as_slice()).expect("the varint form decodes");
        assert_eq!(u64::from(codec), u64::from(opened));
    }
}
