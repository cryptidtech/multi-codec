// SPDX-License-Identifier: MIT or Apache-2.0
//! Tests for the tag column of the multicodec table: each `table.csv` row
//! keeps its tag in the generated `Tag` enum, and each new sigil row decodes
//! from its code and its name.

use multi_codec::{Codec, Tag};

const TABLE_TEXT: &str = include_str!("../table.csv");

/// One `(name, tag, code)` triple per `table.csv` data row, in file order.
/// Each row has five columns, so a five-way split reads the columns even when
/// the description contains a comma.
fn table_rows() -> Vec<(&'static str, &'static str, u64)> {
    TABLE_TEXT
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut fields = line.splitn(5, ',');
            (
                fields.next().expect("name column"),
                fields.next().expect("tag column").trim(),
                fields.next().expect("code column").trim(),
            )
        })
        .map(|(name, tag, code)| {
            (
                name.trim(),
                tag,
                u64::from_str_radix(code.trim_start_matches("0x"), 16)
                    .expect("code column parses as hex"),
            )
        })
        .collect()
}

#[test]
fn table_row_count_matches_the_table() {
    // 896 documented rows, the 16 sigil rows, and the 11 attribute payload
    // and lock-binding rows.
    assert_eq!(table_rows().len(), 923);
    // The first row stays the default so appended rows never change `Default`.
    assert_eq!(Codec::try_from("identity").ok(), Some(Codec::default()));
}

#[test]
fn every_row_decodes_from_code_and_name() {
    for (name, tag, code) in table_rows() {
        let codec = Codec::try_from(name).unwrap_or_else(|e| panic!("name {name}: {e}"));
        let codec_by_code =
            Codec::try_from(code).unwrap_or_else(|e| panic!("code 0x{code:x}: {e}"));
        assert_eq!(codec, codec_by_code);
        assert_eq!(codec.code(), code);
        assert_eq!(codec.as_str(), name);
        assert_eq!(codec.tag().name(), tag, "tag of {name}");
    }
}

#[test]
fn every_multihash_row_carries_the_multihash_tag() {
    let checked = table_rows()
        .into_iter()
        .filter(|(_, tag, _)| *tag == "multihash")
        .map(|(name, _, _)| {
            let codec = Codec::try_from(name).expect("known name");
            assert!(matches!(codec.tag(), Tag::Multihash));
        })
        .count();
    assert!(checked > 0, "the table has multihash rows");
}

#[test]
fn new_sigil_rows_decode_from_their_code_and_name() {
    // (name, code, tag): the hybrid encapsulation keys, the key establishment
    // algorithms, and the proof-of-possession generators of the tectonic
    // sigil plans.
    const NEW_ROWS: &[(&str, u64, Tag)] = &[
        ("p256-mlkem768-pub", 0x12_33, Tag::Key),
        ("p384-mlkem1024-pub", 0x12_40, Tag::Key),
        ("ml-dsa-87-pop", 0xd0_4010, Tag::Pop),
        ("slh-dsa-sha2-256s-pop", 0xd0_4011, Tag::Pop),
        ("slh-dsa-sha2-256f-pop", 0xd0_4012, Tag::Pop),
        ("slh-dsa-shake256s-pop", 0xd0_4013, Tag::Pop),
        ("slh-dsa-shake256f-pop", 0xd0_4014, Tag::Pop),
        ("xmss-sha2-10-256-pop", 0xd0_4015, Tag::Pop),
        ("xmss-sha2-16-256-pop", 0xd0_4016, Tag::Pop),
        ("xmss-sha2-20-256-pop", 0xd0_4017, Tag::Pop),
        ("mock-kem-pop", 0xd0_4018, Tag::Pop),
        ("mlkem-768", 0xd0_4020, Tag::Kem),
        ("mlkem-1024", 0xd0_4021, Tag::Kem),
        ("x25519-mlkem768", 0xd0_4022, Tag::Kem),
        ("p256-mlkem768", 0xd0_4023, Tag::Kem),
        ("p384-mlkem1024", 0xd0_4024, Tag::Kem),
    ];

    for &(name, code, tag) in NEW_ROWS {
        let codec = Codec::try_from(code).unwrap_or_else(|e| panic!("code 0x{code:x}: {e}"));
        assert_eq!(codec, Codec::try_from(name).expect("known name"));
        assert_eq!(codec.tag(), tag);
    }
}

#[test]
fn attribute_payload_rows_decode_from_their_code_and_name() {
    // (name, code): the `serialization` rows for the attribute payload types
    // of `multi-sig` and `multi-key` and for the lock binding of
    // `provenance-log`.
    const PAYLOAD_ROWS: &[(&str, u64)] = &[
        ("threshold-metadata", 0xd0_4030),
        ("threshold-meta-cipher", 0xd0_4031),
        ("threshold-disclosure", 0xd0_4032),
        ("bls12_381-sig-threshold-data", 0xd0_4033),
        ("threshold-participant", 0xd0_4034),
        ("threshold-participants", 0xd0_4035),
        ("keysplit-scheme", 0xd0_4036),
        ("keysplit-dual-payload", 0xd0_4037),
        ("keysplit-share-payload", 0xd0_4038),
        ("bls12_381-key-threshold-data", 0xd0_4039),
        ("provenance-log-lock-binding", 0xd0_4040),
    ];

    for &(name, code) in PAYLOAD_ROWS {
        let codec = Codec::try_from(code).unwrap_or_else(|e| panic!("code 0x{code:x}: {e}"));
        assert_eq!(codec, Codec::try_from(name).expect("known name"));
        assert_eq!(codec.tag(), Tag::Serialization);
    }
}

#[test]
fn lamport_blake3_512_rows_decode_from_their_code_and_name() {
    // (name, code, tag): the Lamport and Lamport-Merkle keys and signatures
    // over BLAKE3-512. Lamport² is a Lamport-Merkle key of depth 1, so
    // genesis and recovery sign with these rows.
    const BLAKE3_512_ROWS: &[(&str, u64, Tag)] = &[
        ("lamport-blake3-512-pub", 0x1a_1f, Tag::Key),
        ("lamport-blake3-512-priv", 0x1a_2f, Tag::Key),
        ("lamport-blake3-512-priv-share", 0x1a_3f, Tag::Key),
        ("lamport-blake3-512-sig", 0x1a_4f, Tag::Multisig),
        ("lamport-blake3-512-sig-share", 0x1a_5f, Tag::Multisig),
        ("lamport-merkle-blake3-512-pub", 0x1a_6f, Tag::Key),
        ("lamport-merkle-blake3-512-priv", 0x1a_7f, Tag::Key),
        ("lamport-merkle-blake3-512-priv-share", 0x1a_8f, Tag::Key),
        ("lamport-merkle-blake3-512-sig", 0x1a_9f, Tag::Multisig),
        (
            "lamport-merkle-blake3-512-sig-share",
            0x1a_af,
            Tag::Multisig,
        ),
    ];

    for &(name, code, tag) in BLAKE3_512_ROWS {
        let codec = Codec::try_from(code).unwrap_or_else(|e| panic!("code 0x{code:x}: {e}"));
        assert_eq!(codec, Codec::try_from(name).expect("known name"));
        assert_eq!(codec.tag(), tag);
    }
}

#[test]
fn tag_names_and_display_match_the_table_text() {
    assert_eq!(Tag::Multihash.name(), "multihash");
    assert_eq!(Tag::Key.to_string(), "key");
    assert_eq!(Tag::Kem.to_string(), "kem");
    assert_eq!(Tag::Pop.to_string(), "pop");
    assert_eq!(Tag::Multiformat.name(), "multiformat");
}
