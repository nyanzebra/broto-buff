//! Call groups: requests with typed replies, and the protocol that holds several groups.

use std::{collections::BTreeMap, collections::HashSet, fmt::Write};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::*;

/// The names a call may not use, because the generated group already does.
const RESERVED: [&str; 3] = ["Request", "Response", "Handlers"];

/// A problem with a specification, found before any code is generated.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SpecError {
    #[error("`requests` and `responses` go together; without them a specification has only `types`, or is a `group` with `calls`")]
    MissingRequests,
    #[error("{0}: a visibility is only for the elements of a tuple struct")]
    VariantVisibility(String),
    #[error("{0}: `{1}` is not a visibility, use `pub`, `pub(crate)`, `pub(super)` or `pub(in path)`")]
    InvalidVisibility(String, String),
    #[error("`calls` and `error` need a `group`")]
    CallsWithoutGroup,
    #[error("group `{0}` cannot have `requests` or `responses`, its calls make them")]
    GroupWithRequests(String),
    #[error("`{0}` is not a valid name")]
    InvalidName(String),
    #[error("group `{0}` has no calls")]
    NoCalls(String),
    #[error("call `{0}` is defined twice")]
    DuplicateCall(String),
    #[error("`{0}` is a name the generator uses, call it something else")]
    ReservedName(String),
    #[error("call `{0}` has no `reply`")]
    MissingReply(String),
    #[error("call `{0}` has no `error`, and its group does not set one")]
    MissingError(String),
    #[error("group `{0}` is defined by more than one file")]
    DuplicateGroup(String),
    #[error("`{0}` needs a `group`")]
    NeedsGroup(&'static str),
    #[error("{location}: `{path}` is not a valid path")]
    InvalidPath { location: String, path: String },
    #[error("a folder's `mod` file only sets `protocol`, it cannot have `{0}`")]
    FolderSpec(&'static str),
}

/// Derives and attributes of the types that a group generates without a spec entry of their own.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProtocolOptions {
    /// Derives added to the default ones, e.g. `Eq`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub derive: Vec<String>,
    /// Attributes emitted verbatim.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attrs: Vec<String>,
}

/// A hand-written protocol that wraps a group, `<module>::Request::<variant>(..)`.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parent {
    /// The module of the parent's `Request` and `Response`, as seen from the generated file,
    /// e.g. `crate::privileged`.
    pub module: String,
    /// The variant of the parent that holds the group. Defaults to the group's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

/// Where a group's calls are wrapped: `<module>::Request::<variant>(..)`.
struct Wrap {
    module: String,
    variant: String,
}

/// A call of a group: its fields, and the type of its reply.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CallDefinition {
    /// The name of the call, and of the struct generated for it.
    pub name: String,
    /// The doc comment of the call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// Derives added to the default ones.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub derive: Vec<String>,
    /// Attributes emitted verbatim on the call's struct.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attrs: Vec<String>,
    /// The discriminant of the call in the group's request and response enums.
    /// Defaults to its position.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<u8>,
    /// The fields of the call.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// What a successful call answers with. Required.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply: Option<FieldType>,
    /// What a failed call answers with. Overrides the group's `error`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<FieldType>,
    /// Free-form metadata. It is accepted, and ignored by the generator.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta: BTreeMap<String, String>,
}

impl CallDefinition {
    fn write_struct(&self, f: &mut dyn Write) -> std::fmt::Result {
        write_type_header(f, &self.doc, &self.derive, &self.attrs)?;
        writeln!(f, "pub struct {} {{", self.name)?;
        for field in &self.fields {
            field.write(f, "pub ")?;
            writeln!(f, ",")?;
        }
        writeln!(f, "}}")
    }

    fn tag_attr(&self) -> String {
        self.tag
            .map(|tag| format!("#[tag({tag})]\n"))
            .unwrap_or_default()
    }
}

fn is_ident(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn is_path(path: &str) -> bool {
    let path = path.strip_prefix("::").unwrap_or(path);
    path.split("::").all(is_ident)
}

fn invalid_path(location: &str, path: &str) -> SpecError {
    SpecError::InvalidPath {
        location: location.to_string(),
        path: path.to_string(),
    }
}

/// Checks the module path of a type and the constant paths of its bounds.
fn check_type(location: &str, ty: &FieldType) -> Result<(), SpecError> {
    use KindedType as K;
    let bound = |bound: &Option<Bound>| match bound {
        Some(Bound::Const(path)) if !is_path(path) => Err(invalid_path(location, path)),
        _ => Ok(()),
    };
    let named = |name: &TypeName| match &name.module {
        Some(module) if !is_path(module) => Err(invalid_path(location, module)),
        _ => Ok(()),
    };
    match ty {
        FieldType::Plain(name) | FieldType::Kinded(K::Named(name)) => named(name),
        FieldType::Kinded(K::Unit) => Ok(()),
        FieldType::Kinded(K::Array { of, .. }) | FieldType::Kinded(K::Option { of }) => {
            check_type(location, of)
        }
        FieldType::Kinded(K::Result { ok, err }) => {
            check_type(location, ok)?;
            check_type(location, err)
        }
        FieldType::Kinded(K::Vec { bound: b, of })
        | FieldType::Kinded(K::HashSet { bound: b, of })
        | FieldType::Kinded(K::BTreeSet { bound: b, of }) => {
            bound(b)?;
            check_type(location, of)
        }
        FieldType::Kinded(K::String { bound: b }) => bound(b),
        FieldType::Kinded(K::HashMap {
            bound: b,
            key,
            value,
        })
        | FieldType::Kinded(K::BTreeMap {
            bound: b,
            key,
            value,
        }) => {
            bound(b)?;
            check_type(location, key)?;
            check_type(location, value)
        }
    }
}

fn check_fields(location: &str, fields: &[Field]) -> Result<(), SpecError> {
    fields
        .iter()
        .try_for_each(|f| check_type(&format!("{location}, field {}", f.name), &f.r#type))
}

fn check_elements(
    location: &str,
    types: &[TupleField],
    allow_vis: bool,
) -> Result<(), SpecError> {
    for (i, field) in types.iter().enumerate() {
        let location = format!("{location}, element {i}");
        if let Some(vis) = field.vis() {
            if !allow_vis {
                return Err(SpecError::VariantVisibility(location));
            }
            if !is_vis(vis) {
                return Err(SpecError::InvalidVisibility(location, vis.to_string()));
            }
        }
        check_type(&location, field.r#type())?;
    }
    Ok(())
}

fn is_vis(vis: &str) -> bool {
    match vis {
        "pub" | "pub(crate)" | "pub(super)" | "pub(self)" => true,
        _ => vis
            .strip_prefix("pub(in ")
            .and_then(|p| p.strip_suffix(')'))
            .is_some_and(is_path),
    }
}

fn check_enum(e: &EnumDefinition) -> Result<(), SpecError> {
    for variant in &e.variants {
        match variant {
            EnumVariant::Struct { name, fields, .. } => {
                check_fields(&format!("type {}, variant {name}", e.name), fields)?
            }
            EnumVariant::Tuple { name, types, .. } => {
                check_elements(&format!("type {}, variant {name}", e.name), types, false)?
            }
            EnumVariant::Unit { .. } => {}
        }
    }
    Ok(())
}

fn check_definitions(definitions: &[TypeDefinition]) -> Result<(), SpecError> {
    for definition in definitions {
        match definition {
            TypeDefinition::Struct(s) => check_fields(&format!("type {}", s.name), &s.fields)?,
            TypeDefinition::Tuple(t) => {
                check_elements(&format!("type {}", t.name), &t.types, true)?
            }
            TypeDefinition::Alias(a) => check_type(&format!("type {}", a.name), &a.r#type)?,
            TypeDefinition::Enum(e) => check_enum(e)?,
        }
    }
    Ok(())
}

fn check_module(module: &Module) -> Result<(), SpecError> {
    check_definitions(&module.types)?;
    module.mods.iter().try_for_each(check_module)
}

impl Specification {
    /// Checks the module paths and bound constants of every type, naming where they are.
    fn check_types(&self) -> Result<(), SpecError> {
        check_definitions(&self.types.definitions)?;
        self.types.modules.iter().try_for_each(check_module)?;
        for e in self.requests.iter().chain(&self.responses) {
            check_enum(e)?;
        }
        Ok(())
    }

    /// Checks that a folder's `mod` file only configures the folder.
    pub(crate) fn validate_folder_spec(&self) -> Result<(), SpecError> {
        let found = [
            (self.group.is_some(), "group"),
            (!self.calls.is_empty(), "calls"),
            (self.error.is_some(), "error"),
            (self.requests.is_some(), "requests"),
            (self.responses.is_some(), "responses"),
            (self.parent.is_some(), "parent"),
            (
                !self.types.definitions.is_empty() || !self.types.modules.is_empty(),
                "types",
            ),
        ];
        match found.iter().find(|(present, _)| *present) {
            Some((_, name)) => Err(SpecError::FolderSpec(name)),
            None => Ok(()),
        }
    }

    /// Checks the specification for mistakes that would otherwise surface as errors in the
    /// generated code, or not at all.
    pub fn validate(&self) -> Result<(), SpecError> {
        self.check_types()?;
        let Some(group) = &self.group else {
            if !self.calls.is_empty() || self.error.is_some() {
                return Err(SpecError::CallsWithoutGroup);
            }
            if self.parent.is_some() {
                return Err(SpecError::NeedsGroup("parent"));
            }
            if self.protocol.is_some() {
                return Err(SpecError::NeedsGroup("protocol"));
            }
            if self.requests.is_some() != self.responses.is_some() {
                return Err(SpecError::MissingRequests);
            }
            return Ok(());
        };

        if self.requests.is_some() || self.responses.is_some() {
            return Err(SpecError::GroupWithRequests(group.clone()));
        }
        if !is_ident(group) {
            return Err(SpecError::InvalidName(group.clone()));
        }
        if self.calls.is_empty() {
            return Err(SpecError::NoCalls(group.clone()));
        }
        if let Some(parent) = &self.parent {
            let location = format!("group {group}, parent");
            if !is_path(&parent.module) {
                return Err(invalid_path(&location, &parent.module));
            }
            if let Some(variant) = parent.variant.as_deref().filter(|v| !is_ident(v)) {
                return Err(SpecError::InvalidName(variant.to_string()));
            }
        }
        if let Some(error) = &self.error {
            check_type(&format!("group {group}, error"), error)?;
        }

        let mut seen = HashSet::new();
        for call in &self.calls {
            let full = format!("{group}.{}", call.name);
            if !is_ident(&call.name) {
                return Err(SpecError::InvalidName(call.name.clone()));
            }
            if RESERVED.contains(&call.name.as_str()) {
                return Err(SpecError::ReservedName(call.name.clone()));
            }
            if !seen.insert(call.name.as_str()) {
                return Err(SpecError::DuplicateCall(full));
            }
            check_fields(&format!("call {full}"), &call.fields)?;
            if let Some(reply) = &call.reply {
                check_type(&format!("call {full}, reply"), reply)?;
            }
            if let Some(error) = &call.error {
                check_type(&format!("call {full}, error"), error)?;
            }
            if call.reply.is_none() {
                return Err(SpecError::MissingReply(full));
            }
            if call.error.is_none() && self.error.is_none() {
                return Err(SpecError::MissingError(full));
            }
        }
        Ok(())
    }

    /// Where the calls of the group are wrapped: in its `parent`, or in the top-level protocol
    /// of the folder it is in.
    fn wrap(&self, in_folder: bool) -> Option<Wrap> {
        let group = self.group.as_deref()?;
        match &self.parent {
            Some(parent) => Some(Wrap {
                module: parent.module.clone(),
                variant: parent.variant.clone().unwrap_or_else(|| group.to_string()),
            }),
            None if in_folder => Some(Wrap {
                module: "super".to_string(),
                variant: group.to_string(),
            }),
            None => None,
        }
    }

    /// Renders the specification as the Rust source of a standalone file, which is a version
    /// of its own: a group's own `Request` and `Response` are the protocol.
    pub fn render(&self) -> Result<String, SpecError> {
        self.render_in(false)
    }

    /// Renders the specification. `in_folder` is for a group that sits in a folder with others,
    /// whose calls are wrapped in the folder's top-level `Request` and `Response`.
    pub(crate) fn render_in(&self, in_folder: bool) -> Result<String, SpecError> {
        self.validate()?;
        let mut out = String::new();
        self.write_file(&mut out, self.wrap(in_folder))
            .expect("writing to a String cannot fail");
        Ok(out)
    }

    fn write_file(&self, out: &mut String, wrap: Option<Wrap>) -> std::fmt::Result {
        writeln!(out, "{HEADER}")?;
        for path in &self.uses {
            writeln!(out, "use {path};")?;
        }
        if !self.uses.is_empty() {
            writeln!(out)?;
        }
        write!(out, "{}", self.types)?;

        match (&self.group, &self.requests, &self.responses) {
            (Some(group), ..) => self.write_group(out, group, wrap),
            (None, None, None) => Ok(()),
            (None, Some(requests), Some(responses)) => {
                write!(out, "{requests}")?;
                writeln!(out)?;
                write!(out, "{responses}")?;
                writeln!(out)
            }
            _ => unreachable!("validated"),
        }
    }

    fn write_group(&self, out: &mut String, group: &str, wrap: Option<Wrap>) -> std::fmt::Result {
        let options = self.protocol.clone().unwrap_or_default();
        for call in &self.calls {
            call.write_struct(out)?;
            writeln!(out)?;
        }

        write_type_header(out, &None, &options.derive, &options.attrs)?;
        writeln!(out, "pub enum Request {{")?;
        for call in &self.calls {
            writeln!(out, "{}{n}({n}),", call.tag_attr(), n = call.name)?;
        }
        writeln!(out, "}}\n")?;

        write_type_header(out, &None, &options.derive, &options.attrs)?;
        writeln!(out, "pub enum Response {{")?;
        for call in &self.calls {
            let (reply, error) = self.answer(call);
            writeln!(
                out,
                "{}{}(Result<{reply}, {error}>),",
                call.tag_attr(),
                call.name
            )?;
        }
        writeln!(out, "}}\n")?;

        let (request, response) = match &wrap {
            Some(w) => (format!("{}::Request", w.module), format!("{}::Response", w.module)),
            None => ("Request".to_string(), "Response".to_string()),
        };
        let wrap = |kind: &str, inner: String| match &wrap {
            Some(w) => format!("{}::{kind}::{}({inner})", w.module, w.variant),
            None => inner,
        };

        for call in &self.calls {
            let n = &call.name;
            let (reply, error) = self.answer(call);
            let request_value = wrap("Request", format!("Request::{n}(self)"));
            let response_pattern = wrap("Response", format!("Response::{n}(r)"));
            let response_value = wrap("Response", format!("Response::{n}(result)"));
            writeln!(
                out,
                "impl ::broto_buff::Call for {n} {{
    const NAME: &'static str = \"{group}.{n}\";
    type Request = {request};
    type Response = {response};
    type Reply = {reply};
    type Error = {error};
    fn request(self) -> {request} {{ {request_value} }}
    #[allow(unreachable_patterns)]
    fn reply(response: {response}) -> Option<Result<{reply}, {error}>> {{
        match response {{ {response_pattern} => Some(r), _ => None }}
    }}
    fn respond(result: Result<{reply}, {error}>) -> {response} {{ {response_value} }}
}}
"
            )?;
        }

        let handlers = self
            .calls
            .iter()
            .map(|call| format!("::broto_buff::Handler<{}>", call.name))
            .collect::<Vec<_>>()
            .join(" + ");
        writeln!(out, "impl Request {{")?;
        writeln!(out, "/// Answers the call with the matching handler.")?;
        writeln!(
            out,
            "pub async fn dispatch<H: Handlers + Sync>(self, handler: &H) -> Response {{ match self {{"
        )?;
        for call in &self.calls {
            let n = &call.name;
            writeln!(
                out,
                "Request::{n}(c) => Response::{n}(<H as ::broto_buff::Handler<{n}>>::call(handler, c).await),"
            )?;
        }
        writeln!(out, "}} }} }}\n")?;
        writeln!(out, "/// Something that can answer every call of the group.")?;
        writeln!(out, "pub trait Handlers: {handlers} {{}}")?;
        writeln!(out, "impl<H: {handlers}> Handlers for H {{}}")
    }

    /// The reply and error types of a call. A call that got here has both, by `validate`.
    fn answer<'a>(&'a self, call: &'a CallDefinition) -> (&'a FieldType, &'a FieldType) {
        let reply = call.reply.as_ref().expect("validated");
        let error = call
            .error
            .as_ref()
            .or(self.error.as_ref())
            .expect("validated");
        (reply, error)
    }
}

/// A group that is part of a folder's protocol.
pub(crate) struct GroupRef<'a> {
    /// The module the group is generated into, the name of its file.
    pub module: &'a str,
    pub spec: &'a Specification,
}

/// Sorts the groups of a folder: by `order`, then by module name.
pub(crate) fn sort_groups(groups: &mut [GroupRef]) {
    groups.sort_by_key(|g| (g.spec.order.unwrap_or(u32::MAX), g.module.to_string()));
}

/// Renders the top-level `Request` and `Response` that hold the groups of a folder.
pub(crate) fn render_protocol(
    groups: &[GroupRef],
    options: &ProtocolOptions,
) -> Result<String, SpecError> {
    let mut seen = HashSet::new();
    for g in groups {
        let name = g.spec.group.as_deref().unwrap_or_default();
        if !seen.insert(name) {
            return Err(SpecError::DuplicateGroup(name.to_string()));
        }
    }

    let variant = |g: &GroupRef| g.spec.group.clone().unwrap_or_default();
    let mut out = String::new();
    (|| -> std::fmt::Result {
        for kind in ["Request", "Response"] {
            write_type_header(&mut out, &None, &options.derive, &options.attrs)?;
            writeln!(out, "pub enum {kind} {{")?;
            for g in groups {
                writeln!(out, "{}({}::{kind}),", variant(g), g.module)?;
            }
            writeln!(out, "}}\n")?;
        }

        let bounds = groups
            .iter()
            .map(|g| format!("{}::Handlers", g.module))
            .collect::<Vec<_>>()
            .join(" + ");
        writeln!(out, "impl Request {{")?;
        writeln!(out, "/// Answers the call with the matching handler.")?;
        writeln!(
            out,
            "pub async fn dispatch<H: {bounds} + Sync>(self, handler: &H) -> Response {{ match self {{"
        )?;
        for g in groups {
            let v = variant(g);
            writeln!(
                out,
                "Request::{v}(r) => Response::{v}(r.dispatch(handler).await),"
            )?;
        }
        writeln!(out, "}} }} }}")
    })()
    .expect("writing to a String cannot fail");
    Ok(out)
}
