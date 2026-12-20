// SPDX-License-Identifier: MIT or Apache-2.0
//! The layout rules of the schemas: every top-level type has one folder, every folder has an
//! entry in the schema documents, and the versions of each folder run from `v1.bare` with no gap.

use std::fs;
use std::path::{Path, PathBuf};

/// The VBARE schemas directory of this crate.
fn schemas_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("schemas")
        .join("vbare")
}

/// The folders of the schemas directory, one entry per top-level type.
fn folders() -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = fs::read_dir(schemas_dir())
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_type().unwrap().is_dir())
        .map(|entry| (entry.file_name().into_string().unwrap(), entry.path()))
        .collect();
    found.sort();
    found
}

/// The version number of one schema file: `v1.bare` is version 1.
fn version_number(folder: &str, file_name: &str) -> u16 {
    let Some((stem, extension)) = file_name.rsplit_once('.') else {
        panic!("`{file_name}` in the {folder} folder has no file type");
    };
    assert_eq!(
        extension, "bare",
        "`{file_name}` in the {folder} folder is not a schema file"
    );
    let version = stem.strip_prefix('v').unwrap_or_else(|| {
        panic!("`{file_name}` in the {folder} folder does not carry a version prefix");
    });
    version.parse().unwrap_or_else(|_| {
        panic!("`{file_name}` in the {folder} folder carries no version number");
    })
}

#[test]
fn readme_documents_every_folder() {
    let readme = fs::read_to_string(schemas_dir().join("README.md")).expect("schemas are readable");
    let found = folders();
    assert!(!found.is_empty(), "the crate has no schema folder");
    for (name, _) in found {
        let heading = format!("## {name}");
        assert!(
            readme.contains(&heading),
            "schemas/vbare/README.md has no `{heading}` section"
        );
    }
}

#[test]
fn versions_run_from_v1_without_gap() {
    let found = folders();
    assert!(!found.is_empty(), "the crate has no schema folder");
    for (name, folder) in found {
        let mut versions: Vec<u16> = fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap())
            .filter(|entry| entry.file_type().unwrap().is_file())
            .map(|entry| {
                let file_name = entry.file_name().into_string().unwrap();
                version_number(&name, &file_name)
            })
            .collect();
        versions.sort_unstable();
        assert!(
            !versions.is_empty(),
            "the {name} folder holds no schema file"
        );
        for (index, version) in versions.iter().copied().enumerate() {
            let expected = u16::try_from(index + 1).expect("schema version above u16");
            assert_eq!(
                version, expected,
                "the versions of the {name} folder run from v1"
            );
        }
    }
}
