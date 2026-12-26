use super::{
    DecodeError, EncodeError, Event, Failure, FailureCode, MAX_KIND_LEN, MAX_OTA_CHUNK_LEN,
    MAX_SSID_LEN, MAX_TEXT_LEN, MAX_TZ_LEN, MAX_WIFI_PASSWORD_LEN, Request, Response, Versions,
    base::v1::{
        BaseRequest, BaseResponse, Clock, Info, Level, LogLine, Network, OtaChunk, System,
        WifiStatus,
    },
    decode_event, decode_item, decode_request, decode_response, decode_versions, encode_event,
    encode_event_to_slice, encode_item, encode_item_to_slice, encode_request,
    encode_request_to_slice, encode_response, encode_response_to_slice, encode_versions,
    encode_versions_to_slice, varint_len_usize,
};
use alloc::{string::ToString, vec};

fn assert_request_golden(req: &Request, expected: &[u8]) {
    let encoded = encode_request(req).expect("request encodes");
    assert_eq!(encoded, expected);
    let mut buf = vec![0u8; expected.len()];
    let slice = encode_request_to_slice(req, &mut buf).expect("request fits in slice");
    assert_eq!(slice, expected);
    let decoded = decode_request(expected).expect("request decodes");
    assert_eq!(&decoded, req);
}

fn assert_response_golden(resp: &Response, expected: &[u8]) {
    let encoded = encode_response(resp).expect("response encodes");
    assert_eq!(encoded, expected);
    let mut buf = vec![0u8; expected.len()];
    let slice = encode_response_to_slice(resp, &mut buf).expect("response fits in slice");
    assert_eq!(slice, expected);
    let decoded = decode_response(expected).expect("response decodes");
    assert_eq!(&decoded, resp);
}

fn assert_event_golden(event: &Event, expected: &[u8]) {
    let encoded = encode_event(event).expect("event encodes");
    assert_eq!(encoded, expected);
    let mut buf = vec![0u8; expected.len()];
    let slice = encode_event_to_slice(event, &mut buf).expect("event fits in slice");
    assert_eq!(slice, expected);
    let decoded = decode_event(expected).expect("event decodes");
    assert_eq!(&decoded, event);
}

#[test]
fn versions_golden_and_round_trip() {
    let versions = Versions {
        base: 1,
        kind: "power-monitor".into(),
        device: 2,
    };
    let expected = [
        0x01, 0x0d, b'p', b'o', b'w', b'e', b'r', b'-', b'm', b'o', b'n', b'i', b't', b'o', b'r',
        0x02,
    ];
    assert_eq!(encode_versions(&versions).expect("encodes"), expected);
    let mut buf = [0u8; Versions::MAX_ENCODED_LEN];
    let slice = encode_versions_to_slice(&versions, &mut buf).expect("fits");
    assert_eq!(slice, expected);
    assert_eq!(decode_versions(&expected).expect("decodes"), versions);
}

#[test]
fn versions_worst_case_fits_max_encoded_len() {
    let worst = Versions {
        base: u16::MAX,
        kind: "a".repeat(MAX_KIND_LEN),
        device: u16::MAX,
    };
    let mut buf = [0u8; Versions::MAX_ENCODED_LEN];
    let slice = encode_versions_to_slice(&worst, &mut buf).expect("worst-case fits");
    assert_eq!(slice.len(), Versions::MAX_ENCODED_LEN);
    assert_eq!(decode_versions(slice).expect("decodes"), worst);
}

#[test]
fn versions_rejects_bad_kind() {
    let too_long = Versions {
        base: 1,
        kind: "a".repeat(MAX_KIND_LEN + 1),
        device: 1,
    };
    let bytes = encode_versions(&too_long).expect("encodes");
    assert!(matches!(
        decode_versions(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    let uppercase = Versions {
        base: 1,
        kind: "Power-Monitor".into(),
        device: 1,
    };
    let bytes = encode_versions(&uppercase).expect("encodes");
    assert!(matches!(
        decode_versions(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    let underscore = Versions {
        base: 1,
        kind: "power_monitor".into(),
        device: 1,
    };
    let bytes = encode_versions(&underscore).expect("encodes");
    assert!(matches!(
        decode_versions(&bytes),
        Err(DecodeError::Invalid(_))
    ));
}

#[test]
fn base_requests_golden_bytes() {
    assert_request_golden(&Request::Base(BaseRequest::Info), &[0x00, 0x00]);
    assert_request_golden(&Request::Base(BaseRequest::System), &[0x00, 0x01]);
    assert_request_golden(&Request::Base(BaseRequest::WifiStatus), &[0x00, 0x02]);
    assert_request_golden(
        &Request::Base(BaseRequest::WifiSet {
            ssid: "home".into(),
            password: "secret12".into(),
        }),
        &[
            0x00, 0x03, 0x04, b'h', b'o', b'm', b'e', 0x08, b's', b'e', b'c', b'r', b'e', b't',
            b'1', b'2',
        ],
    );
    assert_request_golden(&Request::Base(BaseRequest::Networks), &[0x00, 0x04]);
    assert_request_golden(
        &Request::Base(BaseRequest::PasswordSet { new: "pass".into() }),
        &[0x00, 0x05, 0x04, b'p', b'a', b's', b's'],
    );
    assert_request_golden(&Request::Base(BaseRequest::PasswordOff), &[0x00, 0x06]);
    assert_request_golden(&Request::Base(BaseRequest::Reboot), &[0x00, 0x07]);
    assert_request_golden(&Request::Base(BaseRequest::ClockGet), &[0x00, 0x08]);
    assert_request_golden(
        &Request::Base(BaseRequest::ClockSet {
            unix_seconds: 300,
            tz: "UTC".into(),
        }),
        &[0x00, 0x09, 0xac, 0x02, 0x03, b'U', b'T', b'C'],
    );
    assert_request_golden(&Request::Base(BaseRequest::Subscribe), &[0x00, 0x0a]);
    assert_request_golden(&Request::Base(BaseRequest::Unsubscribe), &[0x00, 0x0b]);
    assert_request_golden(
        &Request::Base(BaseRequest::LogRead { from_seq: 128 }),
        &[0x00, 0x0c, 0x80, 0x01],
    );

    let mut ota_expected = vec![0x00, 0x0d, 0x80, 0x20];
    ota_expected.extend_from_slice(&[0xaa; 32]);
    assert_request_golden(
        &Request::Base(BaseRequest::OtaBegin {
            size: 4096,
            sha256: [0xaa; 32],
        }),
        &ota_expected,
    );

    assert_request_golden(
        &Request::Device(vec![0xde, 0xad]),
        &[0x01, 0x02, 0xde, 0xad],
    );
}

#[test]
fn base_responses_golden_bytes() {
    assert_response_golden(
        &Response::Base(BaseResponse::Info(Info {
            kind: "pm".into(),
            hw: "s3".into(),
            version: "1.0".into(),
            api: 1,
            caps: vec!["ota".into()],
            name: "box".into(),
        })),
        &[
            0x00, 0x00, 0x02, b'p', b'm', 0x02, b's', b'3', 0x03, b'1', b'.', b'0', 0x01, 0x01,
            0x03, b'o', b't', b'a', 0x03, b'b', b'o', b'x',
        ],
    );
    assert_response_golden(
        &Response::Base(BaseResponse::System(System {
            free_heap: 256,
            min_free_heap: 128,
            uptime_s: 60,
            reset_reason: "por".into(),
            last_crash: None,
        })),
        &[
            0x00, 0x01, 0x80, 0x02, 0x80, 0x01, 0x3c, 0x03, b'p', b'o', b'r', 0x00,
        ],
    );
    assert_response_golden(
        &Response::Base(BaseResponse::WifiStatus(WifiStatus {
            connected: true,
            ssid: "ap".into(),
            rssi: Some(-65),
            ip: Some("10.0.0.2".into()),
        })),
        &[
            0x00, 0x02, 0x01, 0x02, b'a', b'p', 0x01, 0xbf, 0x01, 0x08, b'1', b'0', b'.', b'0',
            b'.', b'0', b'.', b'2',
        ],
    );
    assert_response_golden(
        &Response::Base(BaseResponse::Networks(vec![Network {
            ssid: "ap".into(),
            rssi: -50,
            secure: true,
        }])),
        &[0x00, 0x03, 0x01, 0x02, b'a', b'p', 0xce, 0x01],
    );
    assert_response_golden(
        &Response::Base(BaseResponse::Clock(Clock {
            unix_seconds: Some(300),
            tz: "UTC".into(),
        })),
        &[0x00, 0x04, 0x01, 0xac, 0x02, 0x03, b'U', b'T', b'C'],
    );
    assert_response_golden(&Response::Base(BaseResponse::Ok), &[0x00, 0x05]);
    assert_response_golden(
        &Response::Device(vec![0x01, 0x02]),
        &[0x01, 0x02, 0x01, 0x02],
    );
    assert_response_golden(&Response::Unsupported, &[0x02]);
    assert_response_golden(
        &Response::Failed(Failure {
            code: FailureCode::BadRequest,
            message: "bad".into(),
        }),
        &[0x03, 0x00, 0x03, b'b', b'a', b'd'],
    );
}

#[test]
fn events_and_stream_items_golden_bytes() {
    assert_event_golden(&Event::State(vec![0x0a, 0x0b]), &[0x00, 0x02, 0x0a, 0x0b]);

    let line = LogLine {
        seq: 5,
        uptime_ms: 1000,
        level: Level::Warn,
        text: "hi".into(),
    };
    let line_bytes = [0x05, 0xe8, 0x07, 0x01, 0x02, b'h', b'i'];
    assert_eq!(encode_item(&line).expect("encodes"), line_bytes);
    let mut line_buf = [0u8; LogLine::MAX_ENCODED_LEN];
    assert_eq!(
        encode_item_to_slice(&line, &mut line_buf).expect("fits"),
        line_bytes
    );
    assert_eq!(decode_item::<LogLine>(&line_bytes).expect("decodes"), line);

    let mut event_bytes = vec![0x01];
    event_bytes.extend_from_slice(&line_bytes);
    assert_event_golden(&Event::Log(line), &event_bytes);

    let chunk = OtaChunk {
        offset: 4096,
        bytes: vec![0xde, 0xad, 0xbe, 0xef],
    };
    let chunk_bytes = [0x80, 0x20, 0x04, 0xde, 0xad, 0xbe, 0xef];
    assert_eq!(encode_item(&chunk).expect("encodes"), chunk_bytes);
    let mut chunk_buf = [0u8; OtaChunk::MAX_ENCODED_LEN];
    assert_eq!(
        encode_item_to_slice(&chunk, &mut chunk_buf).expect("fits"),
        chunk_bytes
    );
    assert_eq!(
        decode_item::<OtaChunk>(&chunk_bytes).expect("decodes"),
        chunk
    );
}

#[test]
fn worst_case_stream_items_and_failures_fit_max_encoded_len() {
    let worst_line = LogLine {
        seq: u32::MAX,
        uptime_ms: u32::MAX,
        level: Level::Debug,
        text: "x".repeat(MAX_TEXT_LEN),
    };
    let mut buf = [0u8; LogLine::MAX_ENCODED_LEN];
    let slice = encode_item_to_slice(&worst_line, &mut buf).expect("worst log fits");
    assert_eq!(slice.len(), LogLine::MAX_ENCODED_LEN);
    assert_eq!(decode_item::<LogLine>(slice).expect("decodes"), worst_line);

    let mut ev_buf = [0u8; Event::MAX_LOG_ENCODED_LEN];
    let ev = Event::Log(worst_line);
    let ev_slice = encode_event_to_slice(&ev, &mut ev_buf).expect("worst log event fits");
    assert_eq!(ev_slice.len(), Event::MAX_LOG_ENCODED_LEN);
    assert_eq!(decode_event(ev_slice).expect("decodes"), ev);

    let worst_chunk = OtaChunk {
        offset: u32::MAX,
        bytes: vec![0x55; MAX_OTA_CHUNK_LEN],
    };
    let mut chunk_buf = vec![0u8; OtaChunk::MAX_ENCODED_LEN];
    let chunk_slice =
        encode_item_to_slice(&worst_chunk, &mut chunk_buf).expect("worst ota chunk fits");
    assert_eq!(chunk_slice.len(), OtaChunk::MAX_ENCODED_LEN);
    assert_eq!(
        decode_item::<OtaChunk>(chunk_slice).expect("decodes"),
        worst_chunk
    );

    let worst_failed = Response::Failed(Failure {
        code: FailureCode::Internal,
        message: "e".repeat(MAX_TEXT_LEN),
    });
    let mut fail_buf = [0u8; Response::MAX_FAILED_ENCODED_LEN];
    let fail_slice =
        encode_response_to_slice(&worst_failed, &mut fail_buf).expect("worst failure fits");
    assert_eq!(fail_slice.len(), Response::MAX_FAILED_ENCODED_LEN);
    assert_eq!(decode_response(fail_slice).expect("decodes"), worst_failed);
}

#[test]
fn unknown_variants_truncated_and_trailing_bytes_are_unsupported() {
    // Unknown Request variant index (2)
    assert_eq!(decode_request(&[0x02]), Err(DecodeError::Unsupported));
    // Unknown BaseRequest variant index (99)
    assert_eq!(decode_request(&[0x00, 99]), Err(DecodeError::Unsupported));
    // Empty and truncated bytes
    assert_eq!(decode_request(&[]), Err(DecodeError::Unsupported));
    assert_eq!(
        decode_request(&[0x00, 0x03, 0x04, b'a']),
        Err(DecodeError::Unsupported)
    );
    // Trailing garbage after a valid Info request
    assert_eq!(
        decode_request(&[0x00, 0x00, 0xff]),
        Err(DecodeError::Unsupported)
    );
    // Unknown Response and Event variants
    assert_eq!(decode_response(&[0x09]), Err(DecodeError::Unsupported));
    assert_eq!(decode_event(&[0x09]), Err(DecodeError::Unsupported));
    assert_eq!(decode_versions(&[0x01]), Err(DecodeError::Unsupported));
}

#[test]
fn request_bound_violations_return_invalid_not_unsupported() {
    // Open Wi-Fi (empty password) is valid
    let open = Request::Base(BaseRequest::WifiSet {
        ssid: "open-net".into(),
        password: "".into(),
    });
    let bytes = encode_request(&open).expect("encodes");
    assert_eq!(decode_request(&bytes).expect("open wifi allowed"), open);

    // Too-long SSID
    let bad_ssid = Request::Base(BaseRequest::WifiSet {
        ssid: "s".repeat(MAX_SSID_LEN + 1),
        password: "".into(),
    });
    let bytes = encode_request(&bad_ssid).expect("encodes");
    assert!(matches!(
        decode_request(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    // Too-short non-empty Wi-Fi password (7 bytes)
    let short_pw = Request::Base(BaseRequest::WifiSet {
        ssid: "home".into(),
        password: "1234567".into(),
    });
    let bytes = encode_request(&short_pw).expect("encodes");
    assert!(matches!(
        decode_request(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    // Too-long Wi-Fi password (65 bytes)
    let long_pw = Request::Base(BaseRequest::WifiSet {
        ssid: "home".into(),
        password: "p".repeat(MAX_WIFI_PASSWORD_LEN + 1),
    });
    let bytes = encode_request(&long_pw).expect("encodes");
    assert!(matches!(
        decode_request(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    // Too-long timezone
    let bad_tz = Request::Base(BaseRequest::ClockSet {
        unix_seconds: 1,
        tz: "Z".repeat(MAX_TZ_LEN + 1),
    });
    let bytes = encode_request(&bad_tz).expect("encodes");
    assert!(matches!(
        decode_request(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    // Too-long PasswordSet
    let bad_pw_set = Request::Base(BaseRequest::PasswordSet {
        new: "p".repeat(MAX_TEXT_LEN + 1),
    });
    let bytes = encode_request(&bad_pw_set).expect("encodes");
    assert!(matches!(
        decode_request(&bytes),
        Err(DecodeError::Invalid(_))
    ));
}

#[test]
fn response_and_item_bound_violations_return_invalid_not_unsupported() {
    // Too-long failure message
    let bad_fail = Response::Failed(Failure {
        code: FailureCode::Busy,
        message: "m".repeat(MAX_TEXT_LEN + 1),
    });
    let bytes = encode_response(&bad_fail).expect("encodes");
    assert!(matches!(
        decode_response(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    // Too-long log line
    let bad_log = LogLine {
        seq: 1,
        uptime_ms: 1,
        level: Level::Info,
        text: "l".repeat(MAX_TEXT_LEN + 1),
    };
    let bytes = encode_item(&bad_log).expect("encodes");
    assert!(matches!(
        decode_item::<LogLine>(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    // Oversized OTA chunk
    let bad_chunk = OtaChunk {
        offset: 0,
        bytes: vec![0u8; MAX_OTA_CHUNK_LEN + 1],
    };
    let bytes = encode_item(&bad_chunk).expect("encodes");
    assert!(matches!(
        decode_item::<OtaChunk>(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    // Bad Info fields (bad kind, too-long cap)
    let bad_info = Response::Base(BaseResponse::Info(Info {
        kind: "BAD".into(),
        hw: "s3".into(),
        version: "1.0".into(),
        api: 1,
        caps: vec![],
        name: "box".into(),
    }));
    let bytes = encode_response(&bad_info).expect("encodes");
    assert!(matches!(
        decode_response(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    let bad_cap = Response::Base(BaseResponse::Info(Info {
        kind: "pm".into(),
        hw: "s3".into(),
        version: "1.0".into(),
        api: 1,
        caps: vec!["c".repeat(MAX_TEXT_LEN + 1)],
        name: "box".into(),
    }));
    let bytes = encode_response(&bad_cap).expect("encodes");
    assert!(matches!(
        decode_response(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    // Too-long System last_crash
    let bad_sys = Response::Base(BaseResponse::System(System {
        free_heap: 1,
        min_free_heap: 1,
        uptime_s: 1,
        reset_reason: "por".into(),
        last_crash: Some("c".repeat(MAX_TEXT_LEN + 1)),
    }));
    let bytes = encode_response(&bad_sys).expect("encodes");
    assert!(matches!(
        decode_response(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    // Too-long WifiStatus ip and Network ssid and Clock tz
    let bad_wifi = Response::Base(BaseResponse::WifiStatus(WifiStatus {
        connected: true,
        ssid: "ap".into(),
        rssi: Some(-60),
        ip: Some("1".repeat(MAX_TEXT_LEN + 1)),
    }));
    let bytes = encode_response(&bad_wifi).expect("encodes");
    assert!(matches!(
        decode_response(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    let bad_net = Response::Base(BaseResponse::Networks(vec![Network {
        ssid: "n".repeat(MAX_SSID_LEN + 1),
        rssi: -50,
        secure: false,
    }]));
    let bytes = encode_response(&bad_net).expect("encodes");
    assert!(matches!(
        decode_response(&bytes),
        Err(DecodeError::Invalid(_))
    ));

    let bad_clock = Response::Base(BaseResponse::Clock(Clock {
        unix_seconds: None,
        tz: "Z".repeat(MAX_TZ_LEN + 1),
    }));
    let bytes = encode_response(&bad_clock).expect("encodes");
    assert!(matches!(
        decode_response(&bytes),
        Err(DecodeError::Invalid(_))
    ));
}

#[test]
fn slice_encoding_reports_buffer_too_small_and_errors_display() {
    let mut tiny = [0u8; 1];
    assert_eq!(
        encode_request_to_slice(&Request::Base(BaseRequest::Info), &mut tiny),
        Err(EncodeError::BufferTooSmall)
    );
    assert_eq!(
        EncodeError::BufferTooSmall.to_string(),
        "output buffer too small"
    );
    assert_eq!(
        EncodeError::Serialize.to_string(),
        "failed to serialize value"
    );
    assert_eq!(
        DecodeError::Unsupported.to_string(),
        "unsupported command or wire format"
    );
    assert_eq!(
        DecodeError::Invalid("ssid too long").to_string(),
        "invalid field: ssid too long"
    );
    assert_eq!(varint_len_usize(0), 1);
    assert_eq!(varint_len_usize(127), 1);
    assert_eq!(varint_len_usize(128), 2);
    assert_eq!(varint_len_usize(16383), 2);
    assert_eq!(varint_len_usize(16384), 3);
}

#[test]
fn a_log_event_with_too_long_text_is_invalid() {
    let event = Event::Log(LogLine {
        seq: 1,
        uptime_ms: 2,
        level: Level::Info,
        text: "x".repeat(MAX_TEXT_LEN + 1),
    });
    let bytes = encode_event(&event).expect("encoding has no bounds");
    assert!(matches!(decode_event(&bytes), Err(DecodeError::Invalid(_))));
}
