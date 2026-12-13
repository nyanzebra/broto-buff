//! Every spec in the fixtures and examples must validate against the published schema with a
//! draft-07 validator, which ignores keywords next to `$ref`.

use std::path::{Path, PathBuf};

use jsonschema::Draft;
use serde_json::Value;
use walkdir::WalkDir;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn validator() -> jsonschema::Validator {
    let schema: Value =
        serde_json::from_str(&std::fs::read_to_string(root().join("schemas/spec-schema.json")).unwrap())
            .unwrap();
    jsonschema::options()
        .with_draft(Draft::Draft7)
        .build(&schema)
        .unwrap()
}

fn load(path: &Path) -> Value {
    let content = std::fs::read_to_string(path).unwrap();
    match path.extension().and_then(|e| e.to_str()) {
        Some("yaml") => yaml_serde::from_str(&content).unwrap(),
        Some("toml") => toml::from_str(&content).unwrap(),
        other => panic!("unknown spec format {other:?}"),
    }
}

fn specs() -> Vec<PathBuf> {
    ["tests/fixtures", "examples"]
        .iter()
        .flat_map(|dir| WalkDir::new(root().join(dir)))
        .map(|e| e.unwrap().into_path())
        .filter(|p| {
            p.components().any(|c| c.as_os_str() == "spec")
                && !p.components().any(|c| c.as_os_str() == "target")
                && matches!(p.extension().and_then(|e| e.to_str()), Some("yaml" | "toml"))
        })
        .collect()
}

#[test]
fn every_fixture_and_example_spec_is_valid() {
    let validator = validator();
    let specs = specs();
    assert!(specs.len() >= 10, "found only {specs:?}");
    for path in specs {
        let errors: Vec<String> = validator
            .iter_errors(&load(&path))
            .map(|e| format!("{} at {}", e, e.instance_path()))
            .collect();
        assert!(errors.is_empty(), "{}: {errors:#?}", path.display());
    }
}

#[test]
fn invalid_specs_are_rejected() {
    let validator = validator();
    let invalid = [
        // A kind that does not exist.
        "types: { definitions: [{ kind: Union, name: { name: A } }] }",
        // A struct without a name.
        "types: { definitions: [{ kind: Struct }] }",
        // A tuple element with a visibility that is not a string.
        "types: { definitions: [{ kind: Tuple, name: { name: A }, types: [{ type: { name: u8 }, vis: [pub] }] }] }",
        // A collection kind without its element type.
        "types: { definitions: [{ kind: Struct, name: { name: A }, fields: [{ name: a, type: { kind: Vec } }] }] }",
        // An unknown key of the specification.
        "typos: {}",
    ];
    for spec in invalid {
        let value: Value = yaml_serde::from_str(spec).unwrap();
        assert!(!validator.is_valid(&value), "accepted: {spec}");
    }
}
