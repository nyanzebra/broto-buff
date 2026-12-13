/// This an auto-generated file. Do not edit directly.
#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub struct Segment {
    pub start: super::foo::Point,
    pub end: super::foo::Point,
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Request {
    Segment(Segment),
}

#[derive(broto::Encode, broto::Decode, Clone, Debug, PartialEq)]
pub enum Response {
    Segment(Segment),
}
