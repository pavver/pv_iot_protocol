# base

Frozen versions of the common device command set shared by all pv IoT devices.
It owns versioned wire types and their bounds; it does not own device-specific commands.

- `mod.rs` - version module index
- `v1.rs` - frozen v1 base requests, responses and stream items (`LogLine`, `OtaChunk`)
