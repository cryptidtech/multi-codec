// SPDX-License-Identifier: MIT or Apache-2.0
//! Compiles the BARE schemas of the `schemas` directory into the Rust modules in `OUT_DIR`.
//!
//! `vbare_compiler::process_schemas` prints its own `cargo:rerun-if-changed` line for the
//! schema directory, so this script adds none.
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    vbare_compiler::process_schemas(Path::new("schemas"))
}
