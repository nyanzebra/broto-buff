use std::{
    fmt::Display,
    fs::{create_dir_all, read_to_string, remove_dir_all, write},
    path::Path,
    process::Command,
};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

mod protocol;
pub use protocol::{CallDefinition, SpecError};

mod runtime;
pub use runtime::{Call, Handler};

const HEADER: &str = "/// This an auto-generated file. Do not edit directly.";
const DERIVE: &str = "#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]";
const DEFAULT_DERIVES: [&str; 5] = [
    "Clone",
    "Debug",
    "PartialEq",
    "broto::Encode",
    "broto::Decode",
];

/// Trait for parsing a specification from a string.
/// Users should implement this trait for their own parsers as this
/// crate provides no default implementations.
pub trait Parse {
    type Error: std::error::Error;

    /// Parses the given content into a [`Specification`].
    fn parse(&self, content: &impl AsRef<str>) -> Result<Specification, Self::Error>;
}

/// Represents a type name, optionally with a module prefix.
/// The module prefix should be a fully qualified module path.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct TypeName {
    /// The name of the type.
    pub name: String,

    /// The module prefix, if any.
    pub module: Option<String>,
}

impl Display for TypeName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(module) = &self.module {
            write!(f, "{}::{}", module, self.name)
        } else {
            write!(f, "{}", self.name)
        }
    }
}

/// Represents the type of a field or tuple element.
///
/// A plain `{ name = "f64" }` is shorthand for `{ kind = "Named", name = "f64" }`.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum FieldType {
    /// A structured type (named, array, vec, string, map or set) selected by `kind`.
    Kinded(KindedType),
    /// A named type without an explicit `kind`.
    Plain(TypeName),
}

/// A structured field type.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(tag = "kind")]
#[serde(tag = "kind")]
pub enum KindedType {
    /// A named type such as `bool`, `f64` or a user defined type.
    Named(TypeName),
    /// A fixed-size array, `[T; N]`.
    Array {
        /// The number of elements.
        len: usize,
        /// The element type.
        of: Box<FieldType>,
    },
    /// The unit type `()`.
    Unit,
    /// An `Option<T>`.
    Option {
        /// The wrapped type.
        of: Box<FieldType>,
    },
    /// A `Result<T, E>`.
    Result {
        /// The type of the `Ok` case.
        ok: Box<FieldType>,
        /// The type of the `Err` case.
        err: Box<FieldType>,
    },
    /// A `Vec<T>`.
    Vec {
        /// Maximum length, emitted as `broto::Bounded<Vec<T>, N>`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bound: Option<Bound>,
        /// The element type.
        of: Box<FieldType>,
    },
    /// A `String`.
    String {
        /// Maximum length in bytes, emitted as `broto::Bounded<String, N>`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bound: Option<Bound>,
    },
    /// A `HashMap<K, V>`.
    HashMap {
        /// Maximum length, emitted as `broto::Bounded<HashMap<K, V>, N>`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bound: Option<Bound>,
        /// The key type.
        key: Box<FieldType>,
        /// The value type.
        value: Box<FieldType>,
    },
    /// A `BTreeMap<K, V>`.
    BTreeMap {
        /// Maximum length, emitted as `broto::Bounded<BTreeMap<K, V>, N>`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bound: Option<Bound>,
        /// The key type.
        key: Box<FieldType>,
        /// The value type.
        value: Box<FieldType>,
    },
    /// A `HashSet<T>`.
    HashSet {
        /// Maximum length, emitted as `broto::Bounded<HashSet<T>, N>`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bound: Option<Bound>,
        /// The element type.
        of: Box<FieldType>,
    },
    /// A `BTreeSet<T>`.
    BTreeSet {
        /// Maximum length, emitted as `broto::Bounded<BTreeSet<T>, N>`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bound: Option<Bound>,
        /// The element type.
        of: Box<FieldType>,
    },
}

/// A maximum collection length.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Bound {
    /// A literal length.
    Len(usize),
    /// The path of a `usize` constant, e.g. `MAX_IDS` or `crate::limits::MAX_IDS`.
    /// It must resolve in the module the type is generated into.
    Const(String),
}

impl Display for Bound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Bound::Len(len) => write!(f, "{len}"),
            Bound::Const(path) => write!(f, "{{ {path} }}"),
        }
    }
}

/// Writes `collection`, wrapped in `broto::Bounded` when a bound is given.
fn write_bounded(
    f: &mut std::fmt::Formatter<'_>,
    bound: &Option<Bound>,
    collection: impl Display,
) -> std::fmt::Result {
    match bound {
        Some(bound) => write!(f, "::broto::Bounded<{collection}, {bound}>"),
        None => write!(f, "{collection}"),
    }
}

impl Display for FieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use KindedType::*;
        match self {
            FieldType::Plain(name) | FieldType::Kinded(Named(name)) => write!(f, "{name}"),
            FieldType::Kinded(Array { len, of }) => write!(f, "[{of}; {len}]"),
            FieldType::Kinded(Unit) => write!(f, "()"),
            FieldType::Kinded(Option { of }) => write!(f, "Option<{of}>"),
            FieldType::Kinded(Result { ok, err }) => write!(f, "Result<{ok}, {err}>"),
            FieldType::Kinded(Vec { bound, of }) => {
                write_bounded(f, bound, format_args!("Vec<{of}>"))
            }
            FieldType::Kinded(String { bound }) => write_bounded(f, bound, "String"),
            FieldType::Kinded(HashMap { bound, key, value }) => write_bounded(
                f,
                bound,
                format_args!("::std::collections::HashMap<{key}, {value}>"),
            ),
            FieldType::Kinded(BTreeMap { bound, key, value }) => write_bounded(
                f,
                bound,
                format_args!("::std::collections::BTreeMap<{key}, {value}>"),
            ),
            FieldType::Kinded(HashSet { bound, of }) => {
                write_bounded(f, bound, format_args!("::std::collections::HashSet<{of}>"))
            }
            FieldType::Kinded(BTreeSet { bound, of }) => {
                write_bounded(f, bound, format_args!("::std::collections::BTreeSet<{of}>"))
            }
        }
    }
}

fn write_doc(f: &mut dyn std::fmt::Write, doc: &Option<String>) -> std::fmt::Result {
    for line in doc.iter().flat_map(|doc| doc.lines()) {
        if line.is_empty() {
            writeln!(f, "///")?;
        } else {
            writeln!(f, "/// {line}")?;
        }
    }
    Ok(())
}

fn write_attrs(f: &mut dyn std::fmt::Write, attrs: &[String]) -> std::fmt::Result {
    for attr in attrs {
        writeln!(f, "{attr}")?;
    }
    Ok(())
}

/// Writes the doc comment, derive and attributes of a type.
fn write_type_header(
    f: &mut dyn std::fmt::Write,
    doc: &Option<String>,
    derive: &[String],
    attrs: &[String],
) -> std::fmt::Result {
    write_doc(f, doc)?;
    let mut derives: Vec<&str> = DEFAULT_DERIVES.to_vec();
    for d in derive {
        if !derives.contains(&d.as_str()) {
            derives.push(d);
        }
    }
    writeln!(f, "#[derive({})]", derives.join(", "))?;
    write_attrs(f, attrs)
}

/// Represents a field in a struct or enum.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct Field {
    /// The name of the field.
    pub name: String,
    /// The type of the field.
    pub r#type: FieldType,
    /// The doc comment of the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// Attributes emitted verbatim on the field, e.g. `#[serde(skip)]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attrs: Vec<String>,
}

impl Field {
    fn write(&self, f: &mut dyn std::fmt::Write, vis: &str) -> std::fmt::Result {
        write_doc(f, &self.doc)?;
        write_attrs(f, &self.attrs)?;
        write!(f, "{vis}{}: {}", self.name, self.r#type)
    }
}

impl Display for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.write(f, "pub ")
    }
}

/// Represents a struct definition.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct StructDefinition {
    /// The name of the struct.
    pub name: TypeName,
    /// The fields of the struct.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// The doc comment of the struct.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// Derives added to the default ones, e.g. `Eq` or `serde::Serialize`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub derive: Vec<String>,
    /// Attributes emitted verbatim, e.g. `#[non_exhaustive]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attrs: Vec<String>,
}

impl Display for StructDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write_type_header(f, &self.doc, &self.derive, &self.attrs)?;
        writeln!(f, "pub struct {} {{", self.name)?;
        for field in &self.fields {
            field.write(f, "pub ")?;
            writeln!(f, ",")?;
        }
        writeln!(f, "}}")
    }
}

/// Represents a struct tuple definition.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct TupleDefinition {
    /// The name of the tuple.
    pub name: TypeName,
    /// The types in the tuple.
    pub types: Vec<FieldType>,
    /// The doc comment of the tuple.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// Derives added to the default ones, e.g. `Eq` or `serde::Serialize`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub derive: Vec<String>,
    /// Attributes emitted verbatim, e.g. `#[non_exhaustive]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attrs: Vec<String>,
}

impl Display for TupleDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write_type_header(f, &self.doc, &self.derive, &self.attrs)?;
        writeln!(f, "pub struct {}(", self.name)?;
        for (i, t) in self.types.iter().enumerate() {
            if i < self.types.len() - 1 {
                writeln!(f, "{t},")?;
            } else {
                writeln!(f, "{t}")?;
            }
        }
        writeln!(f, ");")
    }
}

/// Represents a single variant in an enum (struct, tuple, or unit).
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(tag = "kind")]
#[serde(tag = "kind")]
pub enum EnumVariant {
    /// Represents a struct variant.
    Struct {
        /// The name of the struct.
        name: TypeName,
        /// The tag value, if any.
        tag: Option<u8>,
        /// The fields of the struct.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fields: Vec<Field>,
        /// The doc comment of the variant.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        doc: Option<String>,
        /// Attributes emitted verbatim on the variant.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attrs: Vec<String>,
    },
    /// Represents a tuple variant.
    Tuple {
        /// The name of the tuple.
        name: TypeName,
        /// The tag value, if any.
        tag: Option<u8>,
        /// The types in the tuple.
        types: Vec<FieldType>,
        /// The doc comment of the variant.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        doc: Option<String>,
        /// Attributes emitted verbatim on the variant.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attrs: Vec<String>,
    },
    /// Represents a unit variant.
    Unit {
        /// The name of the unit variant.
        name: TypeName,
        /// The tag value, if any.
        tag: Option<u8>,
        /// The doc comment of the variant.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        doc: Option<String>,
        /// Attributes emitted verbatim on the variant.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attrs: Vec<String>,
    },
}

impl EnumVariant {
    fn write_head(
        f: &mut dyn std::fmt::Write,
        doc: &Option<String>,
        attrs: &[String],
        tag: &Option<u8>,
    ) -> std::fmt::Result {
        write_doc(f, doc)?;
        write_attrs(f, attrs)?;
        if let Some(tag) = tag {
            writeln!(f, "#[tag({tag})]")?;
        }
        Ok(())
    }
}

impl Display for EnumVariant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnumVariant::Struct {
                name,
                tag,
                fields,
                doc,
                attrs,
            } => {
                Self::write_head(f, doc, attrs, tag)?;
                write!(f, "\t{} {{\n", name)?;
                for field in fields {
                    field.write(f, "")?;
                    writeln!(f, ",")?;
                }
                writeln!(f, "\t}},")
            }
            EnumVariant::Tuple {
                name,
                tag,
                types,
                doc,
                attrs,
            } => {
                Self::write_head(f, doc, attrs, tag)?;
                write!(f, "\t{}(", name)?;
                for (i, r#type) in types.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", r#type)?;
                }
                writeln!(f, "),")
            }
            EnumVariant::Unit {
                name,
                tag,
                doc,
                attrs,
            } => {
                Self::write_head(f, doc, attrs, tag)?;
                writeln!(f, "\t{},", name)
            }
        }
    }
}

/// Represents an enum definition.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct EnumDefinition {
    /// The name of the enum.
    pub name: TypeName,
    /// The variants in the enum.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<EnumVariant>,
    /// The doc comment of the enum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// Derives added to the default ones, e.g. `Eq` or `serde::Serialize`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub derive: Vec<String>,
    /// Attributes emitted verbatim, e.g. `#[non_exhaustive]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attrs: Vec<String>,
}

impl Display for EnumDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write_type_header(f, &self.doc, &self.derive, &self.attrs)?;
        writeln!(f, "pub enum {} {{", self.name)?;
        for variant in &self.variants {
            write!(f, "{}", variant)?;
        }
        writeln!(f, "}}")
    }
}

/// Represents a type definition (enum, struct, or tuple).
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(tag = "kind")]
#[serde(tag = "kind")]
pub enum TypeDefinition {
    /// Represents an enum definition.
    Enum(EnumDefinition),
    /// Represents a struct definition.
    Struct(StructDefinition),
    /// Represents a tuple definition.
    Tuple(TupleDefinition),
}

impl Display for TypeDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeDefinition::Enum(e) => write!(f, "{e}"),
            TypeDefinition::Struct(s) => write!(f, "{s}"),
            TypeDefinition::Tuple(t) => write!(f, "{t}"),
        }?;
        writeln!(f)
    }
}

/// Represents a module containing type definitions.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct Module {
    /// The name of the module.
    pub name: String,
    /// The type definitions in the module.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<TypeDefinition>,
    /// The submodules in the module.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<Module>,
}

impl Display for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "pub mod {} {{", self.name)?;
        for t in &self.types {
            writeln!(f, "\t{t}")?;
        }
        for m in &self.mods {
            writeln!(f, "\t{m}")?;
        }
        writeln!(f, "}}")
    }
}

/// Represents a collection of type definitions and modules.
/// This is the global module that contains all type definitions and submodules.
#[derive(Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct Types {
    /// The type definitions in the global module.
    #[serde(default)]
    pub definitions: Vec<TypeDefinition>,
    /// The submodules in the global module.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modules: Vec<Module>,
}

impl Display for Types {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for t in &self.definitions {
            write!(f, "{t}")?;
        }
        for m in &self.modules {
            writeln!(f, "{m}")?;
        }
        Ok(())
    }
}

/// Represents the entire specification, including type definitions and requests/responses.
///
/// A specification either lists `requests` and `responses` itself, or is a `group` of `calls`,
/// from which those are generated.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct Specification {
    /// The collection of type definitions and modules.
    #[serde(default)]
    pub types: Types,
    /// The enum definition for requests. Not used with `group`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requests: Option<EnumDefinition>,
    /// The enum definition for responses. Not used with `group`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub responses: Option<EnumDefinition>,
    /// Paths brought in with a `use` at the top of the generated file,
    /// e.g. `crate::ids::AccountId`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uses: Vec<String>,
    /// The name of the group of calls. It is the first half of each call's name,
    /// `<group>.<call>`, and the name of the group in a folder's top-level protocol.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// What a failed call of the group answers with, unless the call sets its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<FieldType>,
    /// The calls of the group, in wire order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<CallDefinition>,
    /// The position of the group in its folder's top-level protocol.
    /// Groups without an `order` come last, by file name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<u32>,
}

/// Panics if the specification is not valid; use [`Specification::render`] to get the error.
impl Display for Specification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let rendered = self.render().map_err(|_| std::fmt::Error)?;
        f.write_str(&rendered)
    }
}

pub fn generate<P>(
    parse: P,
    input_dir: impl AsRef<Path>,
    output_dir: impl AsRef<Path>,
    ext_filter: &str,
) -> std::io::Result<()>
where
    P: Parse,
    P::Error: std::error::Error,
{
    let input_dir = input_dir.as_ref();
    let output_dir = output_dir.as_ref();

    if !input_dir.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "folder not found",
        ));
    }

    println!("cargo:info=generating broto-buff bindings for files in {input_dir:?}");

    let mut versions: Vec<Version> = vec![];

    for entry in WalkDir::new(input_dir)
        .min_depth(1)
        .max_depth(1)
        .sort_by_file_name()
    {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                println!("cargo:warning=failed to handle entry due to {err}");
                continue;
            }
        };
        println!("cargo:info=checking file {entry:?}");

        let path = entry.path();
        if path.is_file() {
            match read_spec(&parse, path, ext_filter) {
                Some((name, spec)) => versions.push(Version {
                    name,
                    specs: vec![],
                    single: Some(spec),
                }),
                None => println!("cargo:warning=path {path:?} is not valid"),
            }
        } else if path.is_dir() {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let mut specs = vec![];
            for inner in WalkDir::new(path)
                .min_depth(1)
                .max_depth(1)
                .sort_by_file_name()
                .into_iter()
                .filter_map(Result::ok)
                .filter(|e| e.path().is_file())
            {
                match read_spec(&parse, inner.path(), ext_filter) {
                    Some(spec) => specs.push(spec),
                    None => println!("cargo:warning=path {:?} is not valid", inner.path()),
                }
            }
            if specs.is_empty() {
                println!("cargo:warning=folder {path:?} has no specification files");
            } else {
                versions.push(Version {
                    name: name.to_string(),
                    specs,
                    single: None,
                });
            }
        }
    }

    let names: Vec<String> = versions.iter().map(|v| v.name.clone()).collect();

    // Render everything before touching the output, so that a bad specification
    // fails the build without wiping the previous output.
    let mut files = vec![
        (output_dir.join("version.rs"), make_version_rs(&names)),
        (output_dir.join("mod.rs"), make_mod_rs(&names)),
    ];
    for version in &versions {
        let invalid = |file: &str, err: SpecError| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{}/{file}: {err}", version.name),
            )
        };

        if let Some(spec) = &version.single {
            let content = spec.render().map_err(|e| invalid(&version.name, e))?;
            files.push((output_dir.join(format!("{}.rs", version.name)), content));
            continue;
        }

        let dir = output_dir.join(&version.name);
        let mut groups: Vec<protocol::GroupRef> = version
            .specs
            .iter()
            .filter(|(_, spec)| spec.group.is_some())
            .map(|(module, spec)| protocol::GroupRef { module, spec })
            .collect();
        protocol::sort_groups(&mut groups);

        for (name, spec) in &version.specs {
            let content = spec
                .render_in(spec.group.is_some())
                .map_err(|e| invalid(name, e))?;
            files.push((dir.join(format!("{name}.rs")), content));
        }

        let members: Vec<String> = version.specs.iter().map(|(n, _)| n.clone()).collect();
        let mut module = make_submod_rs(&members);
        if !groups.is_empty() {
            module.push('\n');
            module.push_str(&protocol::render_protocol(&groups).map_err(|e| invalid("mod", e))?);
        }
        files.push((dir.join("mod.rs"), module));
    }

    _ = remove_dir_all(&output_dir)
        .inspect_err(|e| println!("cargo:warning=failed to remove dir {output_dir:?}: {e}"));
    create_dir_all(&output_dir)
        .inspect_err(|e| println!("cargo:warning=failed to create dir {output_dir:?}: {e}"))?;

    for (path, content) in &files {
        if let Some(dir) = path.parent() {
            create_dir_all(dir)
                .inspect_err(|e| println!("cargo:warning=failed to create dir {dir:?}: {e}"))?;
        }
        write(path, content)
            .inspect_err(|e| println!("cargo:warning=failed to write {path:?}: {e}"))?;
    }
    // rustfmt follows `mod` declarations, so it runs once every file exists.
    for (path, _) in &files {
        rustfmt(path)?;
    }

    Ok(())
}

/// A generated protocol version: either a single specification file (`v1.yaml`)
/// or a folder of specification files (`v1/foo.yaml`, `v1/bar.yaml`).
struct Version {
    name: String,
    /// The files of a folder version, as `(module name, specification)`.
    specs: Vec<(String, Specification)>,
    /// The specification of a single-file version.
    single: Option<Specification>,
}

/// Reads and parses `path` if its name matches `ext_filter`, returning the module name
/// (the file name up to the first `.`) and the specification.
fn read_spec<P>(parse: &P, path: &Path, ext_filter: &str) -> Option<(String, Specification)>
where
    P: Parse,
    P::Error: std::error::Error,
{
    let filename = path.file_name().and_then(|n| n.to_str())?;
    if !filename.contains(ext_filter) {
        return None;
    }
    println!("cargo:info=found file {filename}");

    let Ok(content) = read_to_string(path) else {
        println!("cargo:warning=failed to read file {filename}");
        return None;
    };
    match parse.parse(&content) {
        Ok(spec) => Some((filename.split('.').next()?.to_string(), spec)),
        Err(err) => {
            println!("cargo:warning=failed to parse file {filename}: {err}");
            None
        }
    }
}

fn make_submod_rs(members: &[String]) -> String {
    let mut content = String::from(HEADER);
    content.push('\n');
    for member in members {
        content.push_str(&format!("pub mod {member};\n"));
    }
    content
}

fn make_mod_rs(versions: &[String]) -> String {
    let mut content = String::default();

    content.push_str(HEADER);
    content.push_str("\n");
    content.push_str(&format!("mod version;"));
    content.push_str("\n");
    content.push_str(&format!("pub use version::*;"));
    content.push_str("\n");

    for variant in versions.iter().map(|s| s.split('.').next().unwrap_or(s)) {
        content.push_str(&format!("pub mod {variant};"));
        content.push_str("\n");
    }

    content
}

fn make_version_rs(versions: &[String]) -> String {
    let mut content = String::default();

    content.push_str(HEADER);
    content.push_str("\n");
    content.push_str(DERIVE);
    content.push_str("\n");
    content.push_str("pub enum Version {\n");
    for variant in versions.iter().map(|s| s.split('.').next().unwrap_or(s)) {
        content.push_str("\t");
        content.push_str(&variant[0..1].to_uppercase());
        content.push_str(&variant[1..]);
        content.push_str(",\n");
    }
    content.push_str("}\n");
    content
}

fn rustfmt(path: &Path) -> std::io::Result<()> {
    let status = Command::new("rustfmt")
        .arg("--edition")
        .arg("2024")
        .arg(path)
        .status()?;

    if !status.success() {
        return Err(std::io::Error::other(format!(
            "rustfmt failed for {}",
            path.display()
        )));
    }

    Ok(())
}

#[cfg(test)]
mod tests {

    use schemars::schema_for;

    use super::*;

    #[ignore = "for making examples"]
    #[test]
    fn yaml_example() {
        println!("ex: {:#?}", yaml_serde::to_string(&test_spec()).unwrap());
    }

    #[ignore = "for making examples"]
    #[test]
    fn toml_example() {
        println!("ex: {:#?}", toml::to_string(&test_spec()).unwrap());
    }

    #[test]
    fn schema() {
        let schema = schema_for!(Specification);
        let json = serde_json::to_string_pretty(&schema).unwrap();
        write("schemas/spec-schema.json", json).unwrap();
    }

    fn test_spec() -> Specification {
        yaml_serde::from_str(
            r#"
types:
  definitions:
    - kind: Struct
      name: { name: Point }
      fields:
        - { name: y, type: { name: f64 } }
    - kind: Enum
      name: { name: Color }
      variants:
        - { kind: Unit, name: { name: Red } }
    - kind: Tuple
      name: { name: Degrees, module: stuff }
      types: []
  modules:
    - name: stuff
      types:
        - kind: Tuple
          name: { name: Degrees }
          types: [{ name: f64 }]
requests:
  name: { name: Request }
responses:
  name: { name: Response }
"#,
        )
        .unwrap()
    }
}
