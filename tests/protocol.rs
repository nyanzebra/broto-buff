//! Compile test: builds against the generated folder version in `fixtures/protocol/expected`
//! (which `golden.rs` keeps in step with the generator) and answers calls through it.
#![cfg(any(feature = "sync", feature = "async"))]

use std::{
    future::Future,
    pin::pin,
    task::{Context, Poll, Waker},
};

use broto_buff::{Call, Handler};

#[path = "fixtures/protocol/expected/mod.rs"]
#[allow(unused_imports)]
mod api;
use api::v1::{self, account, admin};

macro_rules! hand_written {
    ($($name:ident($ty:ty)),*) => {$(
        #[derive(Clone, Debug, Default, PartialEq, Eq, broto::Encode, broto::Decode)]
        pub struct $name(pub $ty);
    )*};
}

// The types the specs name with `module: crate`.
hand_written!(AccountId(u32), SessionId(u32), Reason(u8), Gone(u8));

/// One implementation that answers every call, with a failure.
struct Server;

impl<T> Handler<T> for Server
where
    T: Call + Send,
    T::Error: Default + Send,
{
    fn call(&self, _: T) -> impl Future<Output = Result<T::Reply, T::Error>> + Send {
        async { Err(T::Error::default()) }
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
    }
}

#[test]
fn dispatch_reaches_the_handler_of_each_group() {
    let request = account::Add {
        account: account::Account {
            name: String::from("a").try_into().unwrap(),
        },
    }
    .request();
    assert!(matches!(
        request,
        v1::Request::Account(account::Request::Add(_))
    ));
    assert_eq!(
        block_on(request.dispatch(&Server)),
        v1::Response::Account(account::Response::Add(Err(Reason::default())))
    );

    assert_eq!(
        block_on(admin::Echo { text: "hi".into() }.request().dispatch(&Server)),
        v1::Response::Admin(admin::Response::Echo(Err(Reason::default())))
    );

    // A call with its own error type.
    assert_eq!(
        block_on(account::Touch {}.request().dispatch(&Server)),
        v1::Response::Account(account::Response::Touch(Err(Gone::default())))
    );
}

#[test]
fn replies_are_matched_to_their_call() {
    let response = account::Add::respond(Ok(AccountId(7)));
    assert_eq!(account::Add::reply(response.clone()), Some(Ok(AccountId(7))));
    assert_eq!(account::Remove::reply(response.clone()), None);
    assert_eq!(admin::Ping::reply(response), None);
    assert_eq!(account::Add::NAME, "Account.Add");
}

#[cfg(feature = "sync")]
#[test]
fn groups_are_ordered_by_their_order_field() {
    use broto::Encode;

    // `Admin` has `order: 1`, so it is variant 0 and `Account`, which has none, is variant 1.
    let admin = v1::Request::Admin(admin::Request::Ping(admin::Ping {}));
    let account = v1::Request::Account(account::Request::Touch(account::Touch {}));

    let (mut a, mut b) = (Vec::new(), Vec::new());
    admin.encode(&mut a).unwrap();
    account.encode(&mut b).unwrap();
    assert_eq!(a[0], 0);
    assert_eq!(b[0], 1);
}
