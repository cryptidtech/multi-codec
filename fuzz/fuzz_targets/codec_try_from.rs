#![no_main]

use libfuzzer_sys::fuzz_target;
use multi_codec::Codec;
use multi_codec::prelude::TryDecodeFrom;

// The strict slice rule: `TryFrom<&[u8]>` accepts exactly one varint that
// names a codec in the table and nothing else; every other input is a
// structured `Error`, never a panic.
fuzz_target!(|data: &[u8]| {
    if let Ok(codec) = Codec::try_from(data) {
        // The accepted codec encodes to its minimal varint form, which
        // cannot outgrow the input that carried it, and re-decodes to the
        // same codec with nothing left over.
        let minimal: Vec<u8> = codec.into();
        assert!(minimal.len() <= data.len());
        let (again, rest) = Codec::try_decode_from(&minimal).expect("codec minimal re-encode");
        assert_eq!(again, codec);
        assert_eq!(rest, []);
    }
});
