# src

The crate's modules. Each module's tests sit in a folder of the same name.

- `lib.rs` - the crate root: module list, re-exports, the parse error
- `mac.rs` - the factory MAC, the device's identity on the server
- `short_id.rs` - the eight-character id a person reads, derived from the MAC
- `auth.rs` - the challenge, the message a device signs, signing and checking the answer
- `hex.rs` - lowercase hex text for fixed-size byte values
- `mac/` - tests of the MAC
- `short_id/` - tests of the short id
- `auth/` - tests of authentication
- `command/` - versioned postcard command layer (`commands` feature)
