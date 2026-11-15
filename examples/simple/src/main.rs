use std::collections::VecDeque;

use broto::{Decode, DecodeExt as _, Encode};

mod api;
use api::{spec::*, *};

fn main() {
    let mut buffer = VecDeque::with_capacity(1024);

    let version = Version::Spec;
    let request = Request::Shape(Shape::LineShape {
        start: Point { x: 0.1, y: 0.2 },
        end: Point { x: 0.3, y: 0.4 },
    });
    let response = Response::Shape(Shape::Circle(4.2));

    version.encode(&mut buffer).unwrap();
    request.encode(&mut buffer).unwrap();
    response.encode(&mut buffer).unwrap();
    println!("encoded: {:?}", buffer);

    assert_eq!(version, Version::decode(&mut buffer).unwrap());
    assert_eq!(request, Request::decode(&mut buffer).unwrap());
    assert_eq!(response, Response::decode(&mut buffer).unwrap());
    println!("decoded: {:?}", buffer);

    let packet = Packet {
        valid: true,
        mac: [0xde, 0xad, 0xbe, 0xef, 0x00, 0x01],
        samples: vec![1, 2, 3],
        pairs: vec![[true, false], [false, true]],
    };
    packet.encode(&mut buffer).unwrap();
    assert_eq!(packet, Packet::decode(&mut buffer).unwrap());
}
