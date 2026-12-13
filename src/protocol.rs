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
    #[error("a specification needs either `requests` and `responses`, or a `group` with `calls`")]
    MissingRequests,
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
}

/// A call of a group: its fields, and the type of its reply.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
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

impl Specification {
    /// Checks the specification for mistakes that would otherwise surface as errors in the
    /// generated code, or not at all.
    pub fn validate(&self) -> Result<(), SpecError> {
        let Some(group) = &self.group else {
            if !self.calls.is_empty() || self.error.is_some() {
                return Err(SpecError::CallsWithoutGroup);
            }
            if self.requests.is_none() || self.responses.is_none() {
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
            if call.reply.is_none() {
                return Err(SpecError::MissingReply(full));
            }
            if call.error.is_none() && self.error.is_none() {
                return Err(SpecError::MissingError(full));
            }
        }
        Ok(())
    }

    /// Renders the specification as the Rust source of a standalone file, which is a version
    /// of its own: a group's own `Request` and `Response` are the protocol.
    pub fn render(&self) -> Result<String, SpecError> {
        self.render_in(false)
    }

    /// Renders the specification. `nested` is for a group that sits in a folder with others,
    /// whose calls are wrapped in the folder's top-level `Request` and `Response`.
    pub(crate) fn render_in(&self, nested: bool) -> Result<String, SpecError> {
        self.validate()?;
        let mut out = String::new();
        self.write_file(&mut out, nested)
            .expect("writing to a String cannot fail");
        Ok(out)
    }

    fn write_file(&self, out: &mut String, nested: bool) -> std::fmt::Result {
        writeln!(out, "{HEADER}")?;
        for path in &self.uses {
            writeln!(out, "use {path};")?;
        }
        if !self.uses.is_empty() {
            writeln!(out)?;
        }
        write!(out, "{}", self.types)?;

        match (&self.group, &self.requests, &self.responses) {
            (Some(group), ..) => self.write_group(out, group, nested),
            (None, Some(requests), Some(responses)) => {
                write!(out, "{requests}")?;
                writeln!(out)?;
                write!(out, "{responses}")?;
                writeln!(out)
            }
            _ => unreachable!("validated"),
        }
    }

    fn write_group(&self, out: &mut String, group: &str, nested: bool) -> std::fmt::Result {
        for call in &self.calls {
            call.write_struct(out)?;
            writeln!(out)?;
        }

        write_type_header(out, &None, &[], &[])?;
        writeln!(out, "pub enum Request {{")?;
        for call in &self.calls {
            writeln!(out, "{}{n}({n}),", call.tag_attr(), n = call.name)?;
        }
        writeln!(out, "}}\n")?;

        write_type_header(out, &None, &[], &[])?;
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

        let (request, response) = if nested {
            ("super::Request", "super::Response")
        } else {
            ("Request", "Response")
        };
        let wrap = |kind: &str, inner: String| match nested {
            true => format!("super::{kind}::{group}({inner})"),
            false => inner,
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
pub(crate) fn render_protocol(groups: &[GroupRef]) -> Result<String, SpecError> {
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
            write_type_header(&mut out, &None, &[], &[])?;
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
