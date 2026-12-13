/// This an auto-generated file. Do not edit directly.
#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]
pub enum Request {
    Point(Point),
}

#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]
pub enum Response {
    Point(Point),
}
