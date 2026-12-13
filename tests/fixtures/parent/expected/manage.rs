/// This an auto-generated file. Do not edit directly.
#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Reset {
    pub id: crate::AccountId,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Count {}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Request {
    Reset(Reset),
    Count(Count),
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Response {
    Reset(Result<(), crate::Reason>),
    Count(Result<u32, crate::Reason>),
}

impl ::broto_buff::Call for Reset {
    const NAME: &'static str = "Manage.Reset";
    type Request = crate::privileged::Request;
    type Response = crate::privileged::Response;
    type Reply = ();
    type Error = crate::Reason;
    fn request(self) -> crate::privileged::Request {
        crate::privileged::Request::Manage(Request::Reset(self))
    }
    #[allow(unreachable_patterns)]
    fn reply(response: crate::privileged::Response) -> Option<Result<(), crate::Reason>> {
        match response {
            crate::privileged::Response::Manage(Response::Reset(r)) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<(), crate::Reason>) -> crate::privileged::Response {
        crate::privileged::Response::Manage(Response::Reset(result))
    }
}

impl ::broto_buff::Call for Count {
    const NAME: &'static str = "Manage.Count";
    type Request = crate::privileged::Request;
    type Response = crate::privileged::Response;
    type Reply = u32;
    type Error = crate::Reason;
    fn request(self) -> crate::privileged::Request {
        crate::privileged::Request::Manage(Request::Count(self))
    }
    #[allow(unreachable_patterns)]
    fn reply(response: crate::privileged::Response) -> Option<Result<u32, crate::Reason>> {
        match response {
            crate::privileged::Response::Manage(Response::Count(r)) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<u32, crate::Reason>) -> crate::privileged::Response {
        crate::privileged::Response::Manage(Response::Count(result))
    }
}

impl Request {
    /// Answers the call with the matching handler.
    pub async fn dispatch<H: Handlers + Sync>(self, handler: &H) -> Response {
        match self {
            Request::Reset(c) => {
                Response::Reset(<H as ::broto_buff::Handler<Reset>>::call(handler, c).await)
            }
            Request::Count(c) => {
                Response::Count(<H as ::broto_buff::Handler<Count>>::call(handler, c).await)
            }
        }
    }
}

/// Something that can answer every call of the group.
pub trait Handlers: ::broto_buff::Handler<Reset> + ::broto_buff::Handler<Count> {}
impl<H: ::broto_buff::Handler<Reset> + ::broto_buff::Handler<Count>> Handlers for H {}
