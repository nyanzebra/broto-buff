/// This an auto-generated file. Do not edit directly.
use crate::ids::AccountId;

/// A profile.
///
/// It has a second paragraph.
#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, serde::Serialize, Eq)]
#[non_exhaustive]
pub struct Profile {
    /// Who owns it.
    pub owner: AccountId,
    #[serde(skip)]
    pub parent: Option<crate::ids::AccountId>,
    pub roles: Option<::broto::Bounded<Vec<u8>, { crate::MAX_ROLES }>>,
    pub outcome: Result<(), crate::Reason>,
    pub names: Result<::broto::Bounded<String, 16>, ()>,
    pub secret: crate::Secret,
}

/// A length.
#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]
pub struct Meters(u32);

#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Copy, Eq, Hash)]
pub enum Status {
    /// Everything is fine.
    Ok,
    #[deprecated]
    #[tag(100)]
    Retry,
    /// It broke.
    Failed {
        /// The reason.
        code: u16,
    },
}

#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]
pub enum Request {
    Profile(Profile),
}

#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]
pub enum Response {
    Status(Status),
}
