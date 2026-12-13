/// This an auto-generated file. Do not edit directly.
pub mod account;
pub mod admin;

#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum Request {
    Admin(admin::Request),
    Account(account::Request),
}

#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum Response {
    Admin(admin::Response),
    Account(account::Response),
}

impl Request {
    /// Answers the call with the matching handler.
    pub async fn dispatch<H: admin::Handlers + account::Handlers + Sync>(
        self,
        handler: &H,
    ) -> Response {
        match self {
            Request::Admin(r) => Response::Admin(r.dispatch(handler).await),
            Request::Account(r) => Response::Account(r.dispatch(handler).await),
        }
    }
}
