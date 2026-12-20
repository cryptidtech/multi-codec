// SPDX-License-Identifier: MIT or Apache-2.0
//! Cross-form integration tests of multi-codec
//!
//! This crate is a workspace member only. Its dependency enables the `vbare`
//! feature of `multi-codec` on top of the default features, so the workspace
//! test step builds the varint multiformats form and the sealed VBARE form
//! through feature unification.
