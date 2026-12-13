/// This an auto-generated file. Do not edit directly.
#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
pub struct Ping {}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
pub struct Echo {
    pub text: String,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
pub enum Request {
    Ping(Ping),
    Echo(Echo),
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq, Eq)]
pub enum Response {
    Ping(Result<(), crate::Reason>),
    Echo(Result<String, crate::Reason>),
}

impl ::broto_buff::Call for Ping {
    const NAME: &'static str = "Admin.Ping";
    type Request = super::Request;
    type Response = super::Response;
    type Reply = ();
    type Error = crate::Reason;
    fn request(self) -> super::Request {
        super::Request::Admin(Request::Ping(self))
    }
    #[allow(unreachable_patterns)]
    fn reply(response: super::Response) -> Option<Result<(), crate::Reason>> {
        match response {
            super::Response::Admin(Response::Ping(r)) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<(), crate::Reason>) -> super::Response {
        super::Response::Admin(Response::Ping(result))
    }
}

impl ::broto_buff::Call for Echo {
    const NAME: &'static str = "Admin.Echo";
    type Request = super::Request;
    type Response = super::Response;
    type Reply = String;
    type Error = crate::Reason;
    fn request(self) -> super::Request {
        super::Request::Admin(Request::Echo(self))
    }
    #[allow(unreachable_patterns)]
    fn reply(response: super::Response) -> Option<Result<String, crate::Reason>> {
        match response {
            super::Response::Admin(Response::Echo(r)) => Some(r),
            _ => None,
        }
    }
    fn respond(result: Result<String, crate::Reason>) -> super::Response {
        super::Response::Admin(Response::Echo(result))
    }
}

impl Request {
    /// Answers the call with the matching handler.
    pub async fn dispatch<H: Handlers + Sync>(self, handler: &H) -> Response {
        match self {
            Request::Ping(c) => {
                Response::Ping(<H as ::broto_buff::Handler<Ping>>::call(handler, c).await)
            }
            Request::Echo(c) => {
                Response::Echo(<H as ::broto_buff::Handler<Echo>>::call(handler, c).await)
            }
        }
    }
}

/// Something that can answer every call of the group.
pub trait Handlers: ::broto_buff::Handler<Ping> + ::broto_buff::Handler<Echo> {}
impl<H: ::broto_buff::Handler<Ping> + ::broto_buff::Handler<Echo>> Handlers for H {}
