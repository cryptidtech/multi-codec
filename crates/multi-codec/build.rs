// SPDX-License-Identifier: MIT or Apache-2.0
//! Build script for multi-codec
//!
//! Generates the `Codec` enum, its conversions, and the `Tag` enum from the
//! multicodec table CSV file. With the `vbare` feature it also compiles the
//! BARE schemas of `schemas/vbare` into Rust modules in `OUT_DIR`.

use convert_case::{Case, Converter};
use serde_derive::Deserialize;
use std::{
    collections::{BTreeSet, HashSet},
    fs::File,
    io::Write,
    path::PathBuf,
};

#[derive(Debug, Deserialize)]
struct Record {
    name: String,
    tag: String,
    code: String,
    #[serde(rename = "status")]
    _status: String,
    #[serde(rename = "description")]
    _description: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=table.csv");

    // Input path (table.csv lives in the crate root).
    let input_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("table.csv");

    // The generated file must go into Cargo's OUT_DIR rather than
    // the source tree since docs.rs mounts the src directory as read-only
    let output_path = PathBuf::from(std::env::var("OUT_DIR")?).join("table_gen.rs");

    // Open input file
    let inf = File::open(&input_path).map_err(|e| {
        format!("Failed to open table.csv: {e}. Make sure table.csv exists in the crate root.")
    })?;

    // Open output file
    let mut f =
        File::create(&output_path).map_err(|e| format!("Failed to create table_gen.rs: {e}"))?;

    let mut rdr = csv::Reader::from_reader(inf);
    let conv = Converter::new().to_case(Case::Pascal);

    // Read and validate every row, then generate the output from the table
    // snapshot: the `Tag` enum needs the distinct tag column values of the
    // whole table.
    let mut seen_codes = HashSet::new();
    let mut seen_names = HashSet::new();
    let mut tags = BTreeSet::new();
    let mut records = Vec::new();

    for (row_num, row) in rdr.deserialize().enumerate() {
        let rec: Record =
            row.map_err(|e| format!("Failed to parse CSV row {}: {}", row_num + 2, e))?;

        // Validate record
        let code_str = rec.code.trim();
        if code_str.is_empty() {
            return Err(format!("Empty code at row {}", row_num + 2).into());
        }

        if rec.name.is_empty() {
            return Err(format!("Empty name at row {}", row_num + 2).into());
        }

        if rec.tag.trim().is_empty() {
            return Err(format!("Empty tag at row {}", row_num + 2).into());
        }

        // Check for duplicates — duplicate codes/names produce ambiguous enum
        // variants and must fail the build rather than silently emitting a
        // warning. The Rust compiler would eventually reject duplicate match
        // arms, but failing early in the build script gives a clearer error
        // pointing at the offending CSV row.
        if !seen_codes.insert(code_str.to_string()) {
            return Err(format!(
                "Duplicate code {} at row {} in table.csv — each multicodec code must be unique",
                code_str,
                row_num + 2
            )
            .into());
        }

        if !seen_names.insert(rec.name.clone()) {
            return Err(format!(
                "Duplicate name '{}' at row {} in table.csv — each multicodec name must be unique",
                rec.name,
                row_num + 2
            )
            .into());
        }

        tags.insert(rec.tag.trim().to_string());
        records.push((code_str.to_string(), rec.name, rec.tag.trim().to_string()));
    }

    if records.is_empty() {
        return Err("No records found in table.csv!".into());
    }

    write_tag_enum(&mut f, &tags, &conv)?;
    write_codec_table(&mut f, &records, &conv)?;

    // Flush to ensure all data is written
    f.flush()?;

    #[cfg(feature = "vbare")]
    compile_vbare_schemas()?;

    Ok(())
}

/// Compile the BARE schemas of `schemas/vbare` into the Rust modules in
/// `OUT_DIR`, one module per schema folder and version.
///
/// `vbare_compiler::process_schemas` prints its own `cargo:rerun-if-changed`
/// line for the schema directory, so this function adds none.
#[cfg(feature = "vbare")]
fn compile_vbare_schemas() -> Result<(), Box<dyn std::error::Error>> {
    let schemas = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("schemas")
        .join("vbare");
    vbare_compiler::process_schemas(&schemas)
}

/// Emit the `Tag` enum with one variant per distinct tag column value, a
/// `Display` that writes the tag text, and `name()` for the exact table text.
fn write_tag_enum<W: Write>(
    f: &mut W,
    tags: &BTreeSet<String>,
    conv: &Converter,
) -> Result<(), Box<dyn std::error::Error>> {
    writeln!(f, "/// Tags of the multicodec table rows")?;
    writeln!(f, "///")?;
    writeln!(
        f,
        "/// One variant holds one distinct tag value of the tag column of"
    )?;
    writeln!(
        f,
        "/// `table.csv`. The enum is `#[non_exhaustive]` because a future table"
    )?;
    writeln!(f, "/// update can add a new tag value.")?;
    writeln!(f, "#[non_exhaustive]")?;
    writeln!(
        f,
        "#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]"
    )?;
    writeln!(f, "pub enum Tag {{")?;
    for tag in tags {
        writeln!(f, "    {},", conv.convert(tag))?;
    }
    writeln!(f, "}}")?;

    writeln!(f)?;
    writeln!(f, "impl fmt::Display for Tag {{")?;
    writeln!(
        f,
        "    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {{"
    )?;
    writeln!(f, "        write!(f, \"{{}}\", self.name())")?;
    writeln!(f, "    }}")?;
    writeln!(f, "}}")?;

    writeln!(f)?;
    writeln!(f, "impl Tag {{")?;
    writeln!(f, "    /// The tag text exactly as it appears in the table")?;
    writeln!(f, "    #[inline]")?;
    writeln!(f, "    #[must_use]")?;
    writeln!(f, "    pub const fn name(&self) -> &'static str {{")?;
    writeln!(f, "        match self {{")?;
    for tag in tags {
        writeln!(f, "            Self::{} => \"{}\",", conv.convert(tag), tag)?;
    }
    writeln!(f, "        }}")?;
    writeln!(f, "    }}")?;
    writeln!(f, "}}")?;

    Ok(())
}

/// Emit the `build_codec_enum!` invocation with one row per table record. Each
/// row carries the code, the variant, the canonical name, and the tag.
fn write_codec_table<W: Write>(
    f: &mut W,
    records: &[(String, String, String)],
    conv: &Converter,
) -> Result<(), Box<dyn std::error::Error>> {
    writeln!(f, "build_codec_enum! {{")?;

    for (code_str, name, tag) in records {
        // Classic McEliece key material is deprecated. Key-recovery attacks now
        // solve the TII McEliece challenges, so every McEliece variant carries a
        // deprecation attribute; uses emit a compiler warning. The variants stay
        // compiled and decodable so stored multicodec-tagged data keeps working.
        // See https://github.com/mjosaarinen/tii-solved for the recovered keys.
        // The attribute precedes the variant name inside the tuple so the
        // macro's `expr` fragment stays unambiguous.
        let variant_name = conv.convert(name);
        let tag_variant = conv.convert(tag);
        if name.contains("mceliece") {
            writeln!(
                f,
                "\t{code_str} => (#[deprecated(since = \"1.5.0\", note = \"Classic McEliece key recovery attacks: see https://github.com/mjosaarinen/tii-solved\")] {variant_name}, \"{name}\", Tag::{tag_variant}),"
            )?;
        } else {
            writeln!(
                f,
                "\t{code_str} => ({variant_name}, \"{name}\", Tag::{tag_variant}),"
            )?;
        }
    }

    writeln!(f, "}}")?;

    Ok(())
}
