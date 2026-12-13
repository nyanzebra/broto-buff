/// This an auto-generated file. Do not edit directly.
mod version {
    #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]
    pub enum Version {
        V1,
    }
}
pub use version::*;
pub mod v1 {
    pub mod account {
        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
        pub struct Account {
            pub name: ::broto::Bounded<String, 32>,
        }

        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
        pub struct Page {
            pub accounts: ::broto::Bounded<Vec<Account>, 100>,
        }

        /// Makes an account.
        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
        pub struct Add {
            pub account: Account,
        }

        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
        pub struct List {
            pub after: Option<crate::AccountId>,
        }

        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
        pub struct Remove {
            pub id: crate::AccountId,
        }

        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
        pub struct Touch {}

        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
        #[allow(clippy::large_enum_variant)]
        pub enum Request {
            Add(Add),
            List(List),
            Remove(Remove),
            Touch(Touch),
        }

        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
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
            fn reply(
                response: super::Response,
            ) -> Option<Result<Vec<crate::SessionId>, crate::Reason>> {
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
                    Request::Remove(c) => Response::Remove(
                        <H as ::broto_buff::Handler<Remove>>::call(handler, c).await,
                    ),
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
    }
    pub mod admin {
        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
        pub struct Ping {}

        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
        pub struct Echo {
            pub text: String,
        }

        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
        pub enum Request {
            Ping(Ping),
            Echo(Echo),
        }

        #[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode, Eq)]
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
    }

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
}
