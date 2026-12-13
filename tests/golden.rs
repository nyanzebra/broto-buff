//! Golden-output tests: a spec in, the exact Rust out.
//!
//! Set `UPDATE_GOLDEN=1` to rewrite the expected files after an intended change.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use broto_buff::{Parse, SpecError, Specification, generate};

struct Yaml;

impl Parse for Yaml {
    type Error = yaml_serde::Error;

    fn parse(&self, content: &impl AsRef<str>) -> Result<Specification, Self::Error> {
        yaml_serde::from_str(content.as_ref())
    }
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("broto-buff-{name}-{}", std::process::id()));
    _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn read_tree(root: &Path) -> BTreeMap<PathBuf, String> {
    fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                let relative = path.strip_prefix(root).unwrap().to_path_buf();
                files.insert(relative, fs::read_to_string(&path).unwrap());
            }
        }
    }

    let mut files = BTreeMap::new();
    if root.is_dir() {
        walk(root, root, &mut files);
    }
    files
}

fn check(name: &str) {
    let out = scratch(name);
    generate(Yaml, fixture(name).join("spec"), &out, "yaml").unwrap();
    let actual = read_tree(&out);

    let expected_dir = fixture(name).join("expected");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        _ = fs::remove_dir_all(&expected_dir);
        for (path, content) in &actual {
            let target = expected_dir.join(path);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, content).unwrap();
        }
    }

    let expected = read_tree(&expected_dir);
    assert_eq!(
        actual.keys().collect::<Vec<_>>(),
        expected.keys().collect::<Vec<_>>(),
        "generated files differ"
    );
    for (path, content) in &actual {
        assert_eq!(content, &expected[path], "{} differs", path.display());
    }
    _ = fs::remove_dir_all(&out);
}

fn spec(yaml: &str) -> Specification {
    yaml_serde::from_str(yaml).unwrap()
}

#[test]
fn derives_docs_attrs_and_field_types() {
    check("types");
}

#[test]
fn group_of_calls() {
    check("group");
}

#[test]
fn folder_of_groups_is_a_protocol() {
    check("protocol");
}

const GROUP: &str = "
group: Account
error: { name: Reason }
calls:
  - name: Add
    reply: { name: AccountId }
";

#[test]
fn call_without_reply_is_an_error() {
    let spec = spec(&GROUP.replace("    reply: { name: AccountId }\n", ""));
    assert_eq!(
        spec.render(),
        Err(SpecError::MissingReply("Account.Add".to_string()))
    );
}

#[test]
fn call_without_error_type_is_an_error() {
    let spec = spec(&GROUP.replace("error: { name: Reason }\n", ""));
    assert_eq!(
        spec.render(),
        Err(SpecError::MissingError("Account.Add".to_string()))
    );
}

#[test]
fn group_mistakes_are_errors() {
    let both = format!("{GROUP}\nrequests: {{ name: {{ name: Request }} }}\nresponses: {{ name: {{ name: Response }} }}");
    assert!(matches!(
        spec(&both).render(),
        Err(SpecError::GroupWithRequests(_))
    ));

    let duplicate = format!("{GROUP}  - name: Add\n    reply: {{ name: AccountId }}\n");
    assert_eq!(
        spec(&duplicate).render(),
        Err(SpecError::DuplicateCall("Account.Add".to_string()))
    );

    let reserved = GROUP.replace("name: Add", "name: Request");
    assert_eq!(
        spec(&reserved).render(),
        Err(SpecError::ReservedName("Request".to_string()))
    );

    let empty = GROUP.split("calls:").next().unwrap();
    assert_eq!(
        spec(empty).render(),
        Err(SpecError::NoCalls("Account".to_string()))
    );

    assert_eq!(
        spec("types: {}").render(),
        Err(SpecError::MissingRequests)
    );
}

#[test]
fn unknown_kind_does_not_parse() {
    let err = yaml_serde::from_str::<Specification>(
        "group: A\ncalls:\n  - { name: C, reply: { kind: Nope } }\n",
    )
    .unwrap_err();
    assert!(err.to_string().contains("calls[0]"), "{err}");
}

#[test]
fn bad_spec_fails_before_the_output_is_touched() {
    let input = scratch("bad-in");
    fs::create_dir_all(input.join("v1")).unwrap();
    fs::write(input.join("v1/account.yaml"), GROUP.replace("    reply: { name: AccountId }\n", "")).unwrap();

    let out = scratch("bad-out");
    fs::write(out.join("keep.rs"), "// previous output").unwrap();

    let err = generate(Yaml, &input, &out, "yaml").unwrap_err();
    assert!(err.to_string().contains("Account.Add"), "{err}");
    assert!(out.join("keep.rs").exists());

    _ = fs::remove_dir_all(&input);
    _ = fs::remove_dir_all(&out);
}

#[test]
fn two_files_for_one_group_are_an_error() {
    let input = scratch("dup-in");
    fs::create_dir_all(input.join("v1")).unwrap();
    fs::write(input.join("v1/a.yaml"), GROUP).unwrap();
    fs::write(input.join("v1/b.yaml"), GROUP).unwrap();

    let err = generate(Yaml, &input, scratch("dup-out"), "yaml").unwrap_err();
    assert!(err.to_string().contains("more than one file"), "{err}");

    _ = fs::remove_dir_all(&input);
}
