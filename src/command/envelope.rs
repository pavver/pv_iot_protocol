//! Top-level command envelope separating base and opaque device payloads.

use super::{
    DecodeError, EncodeError, Validate,
    base::v1::{BaseRequest, BaseResponse, LogLine},
    decode_item, encode_item, encode_item_to_slice, validate,
};
use alloc::{string::String, vec::Vec};
use serde::{Deserialize, Serialize};

/// A command sent to a device: either a common base command or opaque
/// device-type bytes forwarded by the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Request {
    /// A common command defined in [`super::base::v1`].
    Base(BaseRequest),
    /// Opaque bytes decoded by the device-type crate (for example `power-monitor-api`).
    Device(Vec<u8>),
}

impl Validate for Request {
    fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::Base(req) => req.validate(),
            Self::Device(_) => Ok(()),
        }
    }
}

/// Machine-readable category of a command failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FailureCode {
    /// The request failed validation or had illegal arguments.
    BadRequest,
    /// The caller's role does not allow this action.
    Forbidden,
    /// Another exclusive operation is already in progress.
    Busy,
    /// An unexpected internal error occurred on the peer.
    Internal,
}

/// Error payload carried by [`Response::Failed`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    /// Error category.
    pub code: FailureCode,
    /// Short human-readable description (up to 200 bytes).
    pub message: String,
}

impl Failure {
    /// Worst-case postcard encoded length of a valid [`Failure`] value:
    /// 1-byte code + length varint + `MAX_TEXT_LEN` bytes.
    pub const MAX_ENCODED_LEN: usize =
        1 + super::varint_len_usize(validate::MAX_TEXT_LEN) + validate::MAX_TEXT_LEN;
}

impl Validate for Failure {
    fn validate(&self) -> Result<(), &'static str> {
        validate::check_text(&self.message, "failure message too long")
    }
}

/// A device's answer to a [`Request`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Response {
    /// Answer to a [`BaseRequest`].
    Base(BaseResponse),
    /// Opaque answer to a [`Request::Device`].
    Device(Vec<u8>),
    /// The peer does not recognize the command or version; do not disconnect.
    Unsupported,
    /// The command was recognized but could not be completed.
    Failed(Failure),
}

impl Response {
    /// Worst-case postcard encoded length of [`Response::Failed`]:
    /// 1-byte variant index + [`Failure::MAX_ENCODED_LEN`].
    pub const MAX_FAILED_ENCODED_LEN: usize = 1 + Failure::MAX_ENCODED_LEN;
}

impl Validate for Response {
    fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::Base(resp) => resp.validate(),
            Self::Device(_) | Self::Unsupported => Ok(()),
            Self::Failed(failure) => failure.validate(),
        }
    }
}

/// An asynchronous event emitted by a device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// Opaque device-specific state snapshot or update.
    State(Vec<u8>),
    /// A single device log line.
    Log(LogLine),
}

impl Event {
    /// Worst-case postcard encoded length of [`Event::Log`]:
    /// 1-byte variant index + [`LogLine::MAX_ENCODED_LEN`].
    pub const MAX_LOG_ENCODED_LEN: usize = 1 + LogLine::MAX_ENCODED_LEN;
}

impl Validate for Event {
    fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::State(_) => Ok(()),
            Self::Log(line) => line.validate(),
        }
    }
}

/// Encodes a [`Request`] into a new byte vector.
pub fn encode_request(req: &Request) -> Result<Vec<u8>, EncodeError> {
    encode_item(req)
}

/// Encodes a [`Request`] into `buf` without heap allocation.
pub fn encode_request_to_slice<'a>(
    req: &Request,
    buf: &'a mut [u8],
) -> Result<&'a mut [u8], EncodeError> {
    encode_item_to_slice(req, buf)
}

/// Decodes and validates a [`Request`] from postcard bytes.
pub fn decode_request(bytes: &[u8]) -> Result<Request, DecodeError> {
    decode_item(bytes)
}

/// Encodes a [`Response`] into a new byte vector.
pub fn encode_response(resp: &Response) -> Result<Vec<u8>, EncodeError> {
    encode_item(resp)
}

/// Encodes a [`Response`] into `buf` without heap allocation.
pub fn encode_response_to_slice<'a>(
    resp: &Response,
    buf: &'a mut [u8],
) -> Result<&'a mut [u8], EncodeError> {
    encode_item_to_slice(resp, buf)
}

/// Decodes and validates a [`Response`] from postcard bytes.
pub fn decode_response(bytes: &[u8]) -> Result<Response, DecodeError> {
    decode_item(bytes)
}

/// Encodes an [`Event`] into a new byte vector.
pub fn encode_event(event: &Event) -> Result<Vec<u8>, EncodeError> {
    encode_item(event)
}

/// Encodes an [`Event`] into `buf` without heap allocation.
pub fn encode_event_to_slice<'a>(
    event: &Event,
    buf: &'a mut [u8],
) -> Result<&'a mut [u8], EncodeError> {
    encode_item_to_slice(event, buf)
}

/// Decodes and validates an [`Event`] from postcard bytes.
pub fn decode_event(bytes: &[u8]) -> Result<Event, DecodeError> {
    decode_item(bytes)
}
