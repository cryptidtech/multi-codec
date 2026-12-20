// SPDX-License-Identifier: MIT or Apache-2.0
//! The wire forms and the serde traits of [`crate::Codec`]
//!
//! Each wire form lives in its own module, behind its own feature:
//!
//! - `multiformats` (the `multiformats` feature): the unsigned varint of the
//!   code, with the `multi-trait` impls of `Codec`.
//! - `vbare` (the `vbare` feature): the sealed VBARE message, with
//!   `Codec::seal` and `Codec::open`.
//!
//! The `Serialize` and `Deserialize` impls of `Codec` (the `serde` feature)
//! do not depend on the wire form. Human-readable formats carry the codec
//! name, for example `"ed25519-pub"`. Binary formats carry the bytes of the
//! one wire form that the build enables. The serde traits need exactly one
//! wire form, so a build with `serde` and neither or both of `multiformats`
//! and `vbare` does not compile.

#[cfg(all(
    feature = "serde",
    not(any(feature = "multiformats", feature = "vbare"))
))]
compile_error!(
    "the `serde` feature needs one wire form: enable the `multiformats` or the `vbare` feature"
);

#[cfg(all(feature = "serde", feature = "multiformats", feature = "vbare"))]
compile_error!(
    "the `serde` feature takes one wire form: enable the `multiformats` or the `vbare` feature, not both"
);

#[cfg(feature = "multiformats")]
pub mod multiformats;

#[cfg(feature = "vbare")]
pub mod vbare;

/// The one wire form of the binary serde form
#[cfg(all(feature = "serde", feature = "multiformats", not(feature = "vbare")))]
use self::multiformats as wire;

/// The one wire form of the binary serde form
#[cfg(all(feature = "serde", feature = "vbare", not(feature = "multiformats")))]
use self::vbare as wire;

#[cfg(all(feature = "serde", any(feature = "multiformats", feature = "vbare")))]
mod de;

#[cfg(all(feature = "serde", any(feature = "multiformats", feature = "vbare")))]
mod ser;
