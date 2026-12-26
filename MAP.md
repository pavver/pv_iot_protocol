# pv_iot_protocol

The protocol shared by pv IoT devices and their server: device identity, authentication and optional command layer.
It owns the wire formats; it does not own transport, storage or the server's sessions.

- `src/` - the crate: identity types, hex text forms, auth and optional command layer
- `tests/` - round trips of every text form and parsing of arbitrary text
- `tools/` - agent tools (ub-mode checks)
