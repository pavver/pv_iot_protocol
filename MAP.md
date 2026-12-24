# pv_iot_protocol

The protocol shared by pv IoT devices and their server: device identity and authentication.
It owns the wire formats; it does not own transport, storage or the server's sessions.

- `src/` - the crate: identity types, hex text forms, the challenge and answer
- `tests/` - round trips of every text form and parsing of arbitrary text
- `tools/` - agent tools (ub-mode checks)
