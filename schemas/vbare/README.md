# Schemas

The VBARE schemas of `multi-codec`, compiled with the `vbare` feature. The Rust side lives in `src/serde/vbare`.

The build script compiles each file `v<version>.bare` into one Rust module of `OUT_DIR`. The module of `codec/v1.bare` is `codec_v1`.

A sealed message is the schema version as a little-endian `u16` of two bytes, and then the BARE body. The versions of each type start at `v1.bare`. A released version file stays unchanged. A change of the type adds the next version file.

The schemas hold no nested type. No schema file holds a copy of a nested type.

The repository commits the schemas and not the generated code.

## codec

The top-level type `Codec` is the sigil code of a codec, as one BARE `uint`. The value holds the code only. The name and the description of the algorithm stay in the multi-codec table and are not on the wire. The type has no further fields.

| Item | Value |
| --- | --- |
| Folder | `codec` |
| Versions | `v1.bare` |
| Use | The sealed bytes feed the content hashing of multicodec-tagged values. They are stored and sent. |
| Owner crate | `multi-codec` |
