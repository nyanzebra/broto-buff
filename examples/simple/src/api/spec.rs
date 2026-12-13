/// This an auto-generated file. Do not edit directly.
#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Packet {
    pub valid: bool,
    pub mac: [u8; 6],
    pub samples: ::broto::Bounded<Vec<u16>, 16>,
    pub pairs: Vec<[bool; 2]>,
    pub label: ::broto::Bounded<String, { crate::MAX_LABEL_LEN }>,
    pub tags: ::broto::Bounded<::std::collections::BTreeMap<u8, String>, 4>,
    pub ids: ::broto::Bounded<::std::collections::HashSet<u32>, 8>,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Line {
    pub start: Point,
    pub end: Point,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Color {
    Red,
    Green,
    Blue,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Shape {
    Circle(f64),
    Square { side_length: f64 },
    Rectangle { width: f64, height: f64 },
    LineShape { start: Point, end: Point },
}

pub mod foo {
    #[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
    pub struct Bar {
        pub value: f64,
    }

    #[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
    pub struct Baz {
        pub Bar: Bar,
    }

    #[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
    pub struct FooTest {
        pub Bar_from_poo: super::poo::Bar,
        pub Baz_from_poo: super::poo::Baz,
    }
}

pub mod poo {
    #[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
    pub struct Bar {
        pub value: i32,
    }

    #[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
    pub struct Baz {
        pub Bar: Bar,
    }

    #[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
    pub struct PooTest {
        pub Bar_from_foo: super::foo::Bar,
        pub Baz_from_foo: super::foo::Baz,
    }
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Request {
    Shape(Shape),
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Response {
    Shape(Shape),
}
