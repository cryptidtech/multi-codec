#![no_main]

use libfuzzer_sys::fuzz_target;
use multi_codec::Codec;

// The sealed VBARE envelope rule: `Codec::open` returns either a codec or a
// structured `Error` (the framing rules of `CodecVersioned` at the current
// schema version), never a panic. An envelope that opens re-seals, and the
// re-sealed envelope opens to the same codec again.
fuzz_target!(|data: &[u8]| {
    if let Ok(codec) = Codec::open(data) {
        let sealed = codec.seal();
        let again = Codec::open(&sealed).expect("sealed envelope re-opens");
        assert_eq!(again, codec);
    }
});
