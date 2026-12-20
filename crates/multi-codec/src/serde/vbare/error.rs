// SPDX-License-Identifier: MIT or Apache-2.0
//! The error of the sealed VBARE form.

use thiserror::Error;

/// An error of the sealed VBARE form.
///
/// The variants wrap the errors of the `vbare` runtime, which carries the rejection rules of the
/// sealed framing.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum WireError {
    /// A sealed message does not decode.
    #[error("the sealed message does not decode: {0}")]
    Decode(#[from] ::vbare::DecodeError),

    /// A value does not encode under its schema version.
    #[error("the value does not encode: {0}")]
    Encode(#[from] ::vbare::EncodeError),
}
