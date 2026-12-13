/// This an auto-generated file. Do not edit directly.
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

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Request {
    Shape(Shape),
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Response {
    Shape(Shape),
}
