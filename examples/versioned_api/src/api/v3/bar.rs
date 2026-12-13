/// This an auto-generated file. Do not edit directly.
#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]
pub struct Segment {
    pub start: super::foo::Point,
    pub end: super::foo::Point,
}

#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]
pub enum Request {
    Segment(Segment),
}

#[derive(Clone, Debug, PartialEq, broto::Encode, broto::Decode)]
pub enum Response {
    Segment(Segment),
}
