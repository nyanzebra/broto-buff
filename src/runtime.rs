//! Traits implemented by the code generated for a call group.
//!
//! They live in `broto-buff` itself (and not in `broto`) so that the wire crate stays free of
//! any notion of calls. Crates that use generated groups depend on `broto-buff` at runtime too,
//! not only in their build script.

/// A call with a typed reply. Implemented for the struct generated for each call of a group.
pub trait Call: Sized {
    /// The name of the call, `<group>.<call>`.
    const NAME: &'static str;
    /// What goes on the wire to make the call.
    type Request;
    /// What comes back on the wire.
    type Response;
    /// What a successful call answers with.
    type Reply;
    /// What a failed call answers with.
    type Error;

    /// Wraps the call as the request to send.
    fn request(self) -> Self::Request;
    /// Unwraps the answer to this call from a response.
    /// Returns `None` when the response answers a different call.
    fn reply(response: Self::Response) -> Option<Result<Self::Reply, Self::Error>>;
    /// Wraps the answer to this call as a response.
    fn respond(result: Result<Self::Reply, Self::Error>) -> Self::Response;
}

/// Something that can answer one call.
pub trait Handler<T: Call> {
    /// Answers `call`.
    fn call(&self, call: T) -> impl Future<Output = Result<T::Reply, T::Error>> + Send;
}
