/// This an auto-generated file. Do not edit directly.
/// The roles of an account.
pub type Roles = ::broto::Bounded<Vec<u8>, { crate::MAX_ROLES }>;

#[derive(broto::Encode, broto::Decode, Clone)]
pub struct Secret(
    /// The raw bytes.
    #[serde(skip)]
    pub(crate) Vec<u8>,
    u8,
);

#[derive(broto::Encode, broto::Decode)]
pub enum Shape {
    Dot(#[serde(skip)] u8),
}
