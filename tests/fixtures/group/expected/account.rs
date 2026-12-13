/// This an auto-generated file. Do not edit directly.
#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Account {
    pub name: ::broto::Bounded<String, 32>,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Page {
    pub accounts: ::broto::Bounded<Vec<Account>, 100>,
}

/// Makes an account.
#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Add {
    pub account: Account,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct List {
    pub after: Option<crate::AccountId>,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Remove {
    pub id: crate::AccountId,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Touch {}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Request {
    Add(Add),
    List(List),
    #[tag(10)]
    Remove(Remove),
    Touch(Touch),
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Response {
    Add(Result<crate::AccountId, crate::Reason>),
    List(Result<Page, crate::Reason>),
    #[tag(10)]
    Remove(Result<Vec<crate::SessionId>, crate::Reason>),
    Touch(Result<(), crate::Gone>),
}

impl ::broto_buff::Call for Add {
    const NAME: &'static str = "Account.Add";
    type Request = Request;
    type Response = Response;
    type Reply = crate::AccountId;
    type Error = crate::Reason;
    fn request(self) -> Request {
        Request::Add(self)
    }
    #[allow(unreachable_patterns)]
    fn reply(response: Response) -> Option<Result<crate::AccountId, crate::Reason>> {
        match response {
            Response::Add(r) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<crate::AccountId, crate::Reason>) -> Response {
        Response::Add(result)
    }
}

impl ::broto_buff::Call for List {
    const NAME: &'static str = "Account.List";
    type Request = Request;
    type Response = Response;
    type Reply = Page;
    type Error = crate::Reason;
    fn request(self) -> Request {
        Request::List(self)
    }
    #[allow(unreachable_patterns)]
    fn reply(response: Response) -> Option<Result<Page, crate::Reason>> {
        match response {
            Response::List(r) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<Page, crate::Reason>) -> Response {
        Response::List(result)
    }
}

impl ::broto_buff::Call for Remove {
    const NAME: &'static str = "Account.Remove";
    type Request = Request;
    type Response = Response;
    type Reply = Vec<crate::SessionId>;
    type Error = crate::Reason;
    fn request(self) -> Request {
        Request::Remove(self)
    }
    #[allow(unreachable_patterns)]
    fn reply(response: Response) -> Option<Result<Vec<crate::SessionId>, crate::Reason>> {
        match response {
            Response::Remove(r) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<Vec<crate::SessionId>, crate::Reason>) -> Response {
        Response::Remove(result)
    }
}

impl ::broto_buff::Call for Touch {
    const NAME: &'static str = "Account.Touch";
    type Request = Request;
    type Response = Response;
    type Reply = ();
    type Error = crate::Gone;
    fn request(self) -> Request {
        Request::Touch(self)
    }
    #[allow(unreachable_patterns)]
    fn reply(response: Response) -> Option<Result<(), crate::Gone>> {
        match response {
            Response::Touch(r) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<(), crate::Gone>) -> Response {
        Response::Touch(result)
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
