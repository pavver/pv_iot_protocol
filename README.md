# pv_iot_protocol

Device identity and authentication shared by pv IoT devices (ESP32 firmware) and their server.
`no_std`, no allocation, `#![forbid(unsafe_code)]`.

## Identity: two levels

| Who reads it | Type | Example | What it is |
| :--- | :--- | :--- | :--- |
| the server | `Mac` | `083af28ef734` | the factory MAC; the key a device is stored under |
| a person | `ShortId` | `B78X-5VV8` | eight characters to read from the device and quote to support |

`ShortId::of(mac)` is the first 40 bits of `SHA-256("pv-iot/id/" ‖ MAC)` in
[Crockford base32](https://www.crockford.com/base32.html). The server computes it from the MAC, so the two never
disagree. Two devices may share a short id, never a MAC: about 1 in 10¹² for a pair, about 1 in 20 000 that any
two among 10 000 devices do.

Parsing forgives what people do: `Mac` takes either case and the colon form `08:3A:F2:8E:F7:34`;
`ShortId` takes either case, no dash, `O` for `0` and `I` or `L` for `1`.

```rust
use pv_iot_protocol::{Mac, ShortId};

let mac: Mac = "08:3A:F2:8E:F7:34".parse()?;
assert_eq!(mac.to_string(), "083af28ef734");
assert_eq!(ShortId::of(mac).to_string(), "B78X-5VV8");
assert_eq!("b78x5vv8".parse::<ShortId>()?, ShortId::of(mac));
# Ok::<(), pv_iot_protocol::ParseError>(())
```

## Authentication: challenge and answer

A device holds a key the server made for it. The key never travels:

1. the server sends a one-time `Nonce` (32 random bytes);
2. the device answers with a `Tag`: HMAC-SHA256 under its key over `auth::message(mac, &nonce)`, which is
   `"pv-iot/auth/v1" ‖ MAC ‖ nonce`;
3. the server checks it with `auth::verify` and hands out a session token.

A chip with an HMAC peripheral and the key in read-protected eFuse (ESP32-S3) signs `auth::message` in hardware;
any other device signs in software with `auth::sign`.

```rust
use pv_iot_protocol::{Mac, auth::{self, Key, Nonce}};

let key = Key([7; 32]);
let mac = Mac([0x08, 0x3a, 0xf2, 0x8e, 0xf7, 0x34]);
let nonce = Nonce([1; 32]);
let tag = auth::sign(&key, mac, &nonce);
assert!(auth::verify(&key, mac, &nonce, &tag));
assert!(!auth::verify(&Key([8; 32]), mac, &nonce, &tag));
```

An old device's 128-bit secret becomes its key with `Key::from([u8; 16])`: HMAC pads a short key with zeros, so
it signs as before. `Tag` has no `==` on purpose: compare tags only with `auth::verify`, which takes constant time.

The answer is bound to the device and the nonce, not to the connection: run it over TLS, so no one in the middle
can pass a nonce to a device and its answer back.

`Mac`, `ShortId`, `Nonce` and `Tag` show as text with `Display` and read back with `FromStr`.

## Tests

```sh
cargo test
cargo +nightly miri test --lib
```

The expected short ids and tags come from an independent computation (Python's `hashlib` and `hmac`).

## License

MIT, see [LICENSE](LICENSE).
