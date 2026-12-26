# command

Versioned postcard command layer behind the `commands` feature.
It owns version negotiation, envelopes, validation and item codecs; not transport or device-specific APIs.

- `mod.rs` - re-exports, error types, validation trait and generic postcard item codecs
- `versions.rs` - per-connection protocol version announcement (`Versions`)
- `envelope.rs` - top-level `Request`, `Response`, `Failure` and `Event` envelopes
- `validate.rs` - wire length and character bound checks
- `base/` - frozen versions of the common device command set
- `tests.rs` - golden wire bytes, round trips, unsupported and invalid input tests
