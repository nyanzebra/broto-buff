use std::{
    future::Future,
    pin::pin,
    task::{Context, Poll, Waker},
};

use broto::Encode;
use broto_buff::{Call, Handler};

#[allow(dead_code, unused_imports)]
mod api;
use api::v1::{account, admin};

// The types the specs name with `module: crate` live in hand-written Rust.
#[derive(Clone, Debug, PartialEq, Eq, broto::Encode, broto::Decode)]
pub struct AccountId(pub u32);

#[derive(Clone, Debug, PartialEq, Eq, broto::Encode, broto::Decode)]
pub struct SessionId(pub u32);

#[derive(Clone, Debug, PartialEq, Eq, broto::Encode, broto::Decode)]
pub struct Reason(pub u8);

struct Server;

impl Handler<account::Add> for Server {
    async fn call(&self, call: account::Add) -> Result<AccountId, Reason> {
        println!("adding {:?}", call.account.name);
        Ok(AccountId(1))
    }
}

impl Handler<account::List> for Server {
    async fn call(&self, _: account::List) -> Result<account::Page, Reason> {
        Ok(account::Page {
            accounts: Vec::new().try_into().unwrap(),
        })
    }
}

impl Handler<account::Remove> for Server {
    async fn call(&self, _: account::Remove) -> Result<Vec<SessionId>, Reason> {
        Ok(vec![SessionId(9)])
    }
}

impl Handler<account::Touch> for Server {
    async fn call(&self, _: account::Touch) -> Result<(), Reason> {
        Err(Reason(1))
    }
}

impl Handler<admin::Ping> for Server {
    async fn call(&self, _: admin::Ping) -> Result<(), Reason> {
        Ok(())
    }
}

impl Handler<admin::Echo> for Server {
    async fn call(&self, call: admin::Echo) -> Result<String, Reason> {
        Ok(call.text)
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

fn main() {
    let add = account::Add {
        account: account::Account {
            name: String::from("ada").try_into().unwrap(),
        },
    };
    println!("calling {}", account::Add::NAME);

    // `request()` gives what goes on the wire: the version's own `Request`.
    let request = add.request();
    let mut bytes = Vec::new();
    request.encode(&mut bytes).unwrap();
    println!("encoded: {bytes:?}");

    let response = block_on(request.dispatch(&Server));
    println!("response: {response:?}");
    println!("reply: {:?}", account::Add::reply(response));

    let echo = admin::Echo { text: "hi".into() };
    let response = block_on(echo.request().dispatch(&Server));
    println!("reply: {:?}", admin::Echo::reply(response));
}
