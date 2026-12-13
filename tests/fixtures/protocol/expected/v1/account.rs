/// This an auto-generated file. Do not edit directly.
#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub name: ::broto::Bounded<String, 32>,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub accounts: ::broto::Bounded<Vec<Account>, 100>,
}

/// Makes an account.
#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
pub struct Add {
    pub account: Account,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
pub struct List {
    pub after: Option<crate::AccountId>,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
pub struct Remove {
    pub id: crate::AccountId,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
pub struct Touch {}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum Request {
    Add(Add),
    List(List),
    Remove(Remove),
    Touch(Touch),
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum Response {
    Add(Result<crate::AccountId, crate::Reason>),
    List(Result<Page, crate::Reason>),
    Remove(Result<Vec<crate::SessionId>, crate::Reason>),
    Touch(Result<(), crate::Gone>),
}

impl ::broto_buff::Call for Add {
    const NAME: &'static str = "Account.Add";
    type Request = super::Request;
    type Response = super::Response;
    type Reply = crate::AccountId;
    type Error = crate::Reason;
    fn request(self) -> super::Request {
        super::Request::Account(Request::Add(self))
    }
    #[allow(unreachable_patterns)]
    fn reply(response: super::Response) -> Option<Result<crate::AccountId, crate::Reason>> {
        match response {
            super::Response::Account(Response::Add(r)) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<crate::AccountId, crate::Reason>) -> super::Response {
        super::Response::Account(Response::Add(result))
    }
}

impl ::broto_buff::Call for List {
    const NAME: &'static str = "Account.List";
    type Request = super::Request;
    type Response = super::Response;
    type Reply = Page;
    type Error = crate::Reason;
    fn request(self) -> super::Request {
        super::Request::Account(Request::List(self))
    }
    #[allow(unreachable_patterns)]
    fn reply(response: super::Response) -> Option<Result<Page, crate::Reason>> {
        match response {
            super::Response::Account(Response::List(r)) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<Page, crate::Reason>) -> super::Response {
        super::Response::Account(Response::List(result))
    }
}

impl ::broto_buff::Call for Remove {
    const NAME: &'static str = "Account.Remove";
    type Request = super::Request;
    type Response = super::Response;
    type Reply = Vec<crate::SessionId>;
    type Error = crate::Reason;
    fn request(self) -> super::Request {
        super::Request::Account(Request::Remove(self))
    }
    #[allow(unreachable_patterns)]
    fn reply(response: super::Response) -> Option<Result<Vec<crate::SessionId>, crate::Reason>> {
        match response {
            super::Response::Account(Response::Remove(r)) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<Vec<crate::SessionId>, crate::Reason>) -> super::Response {
        super::Response::Account(Response::Remove(result))
    }
}

impl ::broto_buff::Call for Touch {
    const NAME: &'static str = "Account.Touch";
    type Request = super::Request;
    type Response = super::Response;
    type Reply = ();
    type Error = crate::Gone;
    fn request(self) -> super::Request {
        super::Request::Account(Request::Touch(self))
    }
    #[allow(unreachable_patterns)]
    fn reply(response: super::Response) -> Option<Result<(), crate::Gone>> {
        match response {
            super::Response::Account(Response::Touch(r)) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<(), crate::Gone>) -> super::Response {
        super::Response::Account(Response::Touch(result))
    }
}

impl Request {
    /// Answers the call with the matching handler.
    pub async fn dispatch<H: Handlers + Sync>(self, handler: &H) -> Response {
        match self {
            Request::Add(c) => {
                Response::Add(<H as ::broto_buff::Handler<Add>>::call(handler, c).await)
            }
            Request::List(c) => {
                Response::List(<H as ::broto_buff::Handler<List>>::call(handler, c).await)
            }
            Request::Remove(c) => {
                Response::Remove(<H as ::broto_buff::Handler<Remove>>::call(handler, c).await)
            }
            Request::Touch(c) => {
                Response::Touch(<H as ::broto_buff::Handler<Touch>>::call(handler, c).await)
            }
        }
    }
}

/// Something that can answer every call of the group.
pub trait Handlers:
    ::broto_buff::Handler<Add>
    + ::broto_buff::Handler<List>
    + ::broto_buff::Handler<Remove>
    + ::broto_buff::Handler<Touch>
{
}
impl<
    H: ::broto_buff::Handler<Add>
        + ::broto_buff::Handler<List>
        + ::broto_buff::Handler<Remove>
        + ::broto_buff::Handler<Touch>,
> Handlers for H
{
}
