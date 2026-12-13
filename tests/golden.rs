//! Golden-output tests: a spec in, the exact Rust out.
//!
//! Set `UPDATE_GOLDEN=1` to rewrite the expected files after an intended change.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use broto_buff::{Options, Parse, SpecError, Specification, generate, generate_with};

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
    check_with(name, &Options::default());
}

fn check_with(name: &str, options: &Options) {
    let out = scratch(name);
    generate_with(Yaml, fixture(name).join("spec"), &out, "yaml", options).unwrap();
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

#[test]
fn group_in_a_hand_written_parent_and_no_version_file() {
    check_with("parent", &Options::new().version(false));
}

#[test]
fn inline_file_holds_every_module() {
    let out = scratch("inline");
    let inline = out.join("generated.rs");
    let options = Options::new().inline(&inline);
    generate_with(Yaml, fixture("protocol").join("spec"), out.join("api"), "yaml", &options)
        .unwrap();
    let actual = fs::read_to_string(&inline).unwrap();

    let golden = fixture("protocol").join("inline.rs");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        fs::write(&golden, &actual).unwrap();
    }
    assert_eq!(actual, fs::read_to_string(golden).unwrap());
    _ = fs::remove_dir_all(&out);
}

#[test]
fn unchanged_files_are_not_rewritten_and_stale_ones_are_removed() {
    let out = scratch("stable");
    let input = fixture("protocol").join("spec");
    generate(Yaml, &input, &out, "yaml").unwrap();

    let file = out.join("v1/account.rs");
    let before = fs::metadata(&file).unwrap().modified().unwrap();
    fs::write(out.join("stale.rs"), "").unwrap();
    fs::create_dir_all(out.join("old")).unwrap();
    fs::write(out.join("old/mod.rs"), "").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));

    generate(Yaml, &input, &out, "yaml").unwrap();
    assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), before);
    assert!(!out.join("stale.rs").exists());
    assert!(!out.join("old").exists());

    // A changed file is written.
    fs::write(&file, "// edited").unwrap();
    generate(Yaml, &input, &out, "yaml").unwrap();
    assert_ne!(fs::read_to_string(&file).unwrap(), "// edited");
    _ = fs::remove_dir_all(&out);
}

#[test]
fn parse_errors_name_the_file() {
    let input = scratch("parse-in");
    fs::create_dir_all(input.join("v1")).unwrap();
    fs::write(input.join("v1/account.yaml"), format!("{GROUP}bogus: 1\n")).unwrap();

    let err = generate(Yaml, &input, scratch("parse-out"), "yaml").unwrap_err();
    let message = err.to_string();
    assert!(message.contains("v1/account.yaml"), "{message}");
    assert!(message.contains("bogus"), "{message}");
    _ = fs::remove_dir_all(&input);
}

#[test]
fn bad_paths_name_the_type_or_call() {
    let call = GROUP.replace(
        "reply: { name: AccountId }",
        "fields: [{ name: ids, type: { kind: Vec, bound: 'not a path!', of: { name: u8 } } }]\n    reply: { name: AccountId }",
    );
    let message = spec(&call).render().unwrap_err().to_string();
    assert!(message.contains("call Account.Add, field ids"), "{message}");
    assert!(message.contains("not a path!"), "{message}");

    let ty = "
types:
  definitions:
    - kind: Struct
      name: { name: Profile }
      fields:
        - name: roles
          type: { kind: Option, of: { kind: Vec, bound: 'a b', of: { name: u8 } } }
requests: { name: { name: Request } }
responses: { name: { name: Response } }
";
    let message = spec(ty).render().unwrap_err().to_string();
    assert!(message.contains("type Profile, field roles"), "{message}");
}

#[test]
fn folder_mod_file_only_configures_the_protocol() {
    let input = scratch("mod-in");
    fs::create_dir_all(input.join("v1")).unwrap();
    fs::write(input.join("v1/account.yaml"), GROUP).unwrap();
    fs::write(input.join("v1/mod.yaml"), GROUP).unwrap();

    let err = generate(Yaml, &input, scratch("mod-out"), "yaml").unwrap_err();
    assert!(err.to_string().contains("mod.yaml"), "{err}");
    _ = fs::remove_dir_all(&input);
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

#[test]
fn aliases_tuple_element_details_and_no_default_derives() {
    check("shapes");
}

#[test]
fn a_specification_may_hold_only_types() {
    let types = "
types:
  definitions:
    - kind: Struct
      name: { name: Point }
";
    let out = spec(types).render().unwrap();
    assert!(out.contains("#[derive(broto::Encode, broto::Decode)]\npub struct Point"), "{out}");

    let half = format!("{types}requests: {{ name: {{ name: Request }} }}\n");
    assert_eq!(spec(&half).render().unwrap_err(), SpecError::MissingRequests);
}

#[test]
fn visibility_is_for_tuple_structs_only() {
    let variant = "
types:
  definitions:
    - kind: Enum
      name: { name: Shape }
      variants:
        - kind: Tuple
          name: { name: Dot }
          types: [{ type: { name: u8 }, vis: pub }]
";
    let message = spec(variant).render().unwrap_err().to_string();
    assert!(message.contains("type Shape, variant Dot, element 0"), "{message}");

    let bad = "
types:
  definitions:
    - kind: Tuple
      name: { name: Id }
      types: [{ type: { name: u8 }, vis: 'pub; fn x' }]
";
    let message = spec(bad).render().unwrap_err().to_string();
    assert!(message.contains("not a visibility"), "{message}");
}

#[test]
fn yaml_anchors_share_derive_lists() {
    let out = spec(
        "
types:
  definitions:
    - kind: Struct
      name: { name: A }
      derive: &common [Clone, Debug]
    - kind: Struct
      name: { name: B }
      derive: *common
",
    )
    .render()
    .unwrap();
    assert_eq!(out.matches("#[derive(broto::Encode, broto::Decode, Clone, Debug)]").count(), 2, "{out}");
}
