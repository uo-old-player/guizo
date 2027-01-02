// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project, for the library `http2` of Open Rattle
// (https://github.com/openrattleorg/rattle), which has no such file at commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2.

//! The client's side of a connection against the server's side of this crate, and against frames written by hand.

use crate::client::{Config, Connection, Event};
use crate::conn;
use crate::frame::{decode, encode, setting, ErrorCode, Frame, MAX_WINDOW};
use crate::hpack::{Encoder, Header};

fn field(name: &str, value: &str) -> Header {
    Header::new(name.as_bytes(), value.as_bytes())
}

fn request() -> Vec<Header> {
    vec![field(":method", "GET"), field(":scheme", "http"), field(":authority", "h"), field(":path", "/")]
}

fn status(code: &str) -> Vec<Header> {
    vec![field(":status", code)]
}

fn client() -> Connection {
    Connection::new(Config::default()).unwrap()
}

fn bytes_of(frames: &[Frame]) -> Vec<u8> {
    let mut out = Vec::new();
    for one in frames {
        encode(one, &mut out);
    }
    out
}

/// The frames in what a client wrote, without the preface if it is there.
fn frames(bytes: &[u8]) -> Vec<Frame> {
    let mut rest = bytes.strip_prefix(&crate::frame::PREFACE[..]).unwrap_or(bytes);
    let mut out = Vec::new();
    while let Some((one, used)) = decode(rest, MAX_WINDOW).unwrap() {
        out.push(one);
        rest = &rest[used..];
    }
    assert!(rest.is_empty());
    out
}

/// A client whose server has sent its SETTINGS, with one stream open.
fn started(params: Vec<(u16, u32)>, end_stream: bool) -> Connection {
    let mut client = client();
    assert_eq!(client.recv(&bytes_of(&[Frame::Settings { ack: false, params }])), []);
    assert_eq!(client.open(&request(), end_stream), Some(1));
    client.take_output();
    client
}

fn head(stream: u32, fields: &[Header], end_stream: bool) -> Frame {
    let mut block = Vec::new();
    // Each block has its own table, so only static names are used here.
    Encoder::new(false).encode(fields, &mut block);
    Frame::Headers { stream, end_stream, end_headers: true, priority: None, block }
}

fn data(stream: u32, size: usize, end_stream: bool) -> Frame {
    Frame::Data { stream, end_stream, data: vec![7; size] }
}

/// The two sides talk until neither has more to say. The server answers each request with its own body.
#[test]
fn many_requests_with_bodies_go_over_one_connection() {
    let mut client = client();
    let mut server = conn::Connection::new(conn::Config::default()).unwrap();
    let body: Vec<u8> = (0..400_000u32).map(|i| (i % 251) as u8).collect();
    for round in 0..4u32 {
        let stream = client.open(&request(), false).unwrap();
        assert_eq!(stream, 1 + 2 * round);
        let (mut sent, mut back, mut got, mut answered) = (0, Vec::new(), Vec::new(), 0);
        let mut done = false;
        while !done {
            if sent < body.len() {
                sent += client.send_data(stream, &body[sent..]);
            }
            for event in server.recv(&client.take_output()) {
                match event {
                    conn::Event::Data { data, end_stream, .. } => {
                        server.release(stream, data.len() as u32).unwrap();
                        back.extend(data);
                        if end_stream {
                            server.send_headers(stream, &status("103"), false).unwrap();
                            server.send_headers(stream, &status("200"), false).unwrap();
                        }
                    }
                    conn::Event::Request { headers, .. } => assert_eq!(headers, request()),
                    other => panic!("{other:?}"),
                }
            }
            if back.len() == body.len() && answered < back.len() {
                answered += server.send_data(stream, &back[answered..], false).unwrap();
                if answered == back.len() {
                    server.send_headers(stream, &[field("x-sum", "1")], true).unwrap();
                }
            }
            for event in client.recv(&server.take_output()) {
                match event {
                    Event::Interim { headers, .. } => assert_eq!(headers, status("103")),
                    Event::Response { headers, end_stream, .. } => assert_eq!((headers, end_stream), (status("200"), false)),
                    Event::Data { data, end_stream, .. } => {
                        assert!(!end_stream);
                        client.release(stream, data.len() as u32);
                        got.extend(data);
                    }
                    Event::Trailers { headers, .. } => {
                        assert_eq!(headers, [field("x-sum", "1")]);
                        done = true;
                    }
                    other => panic!("{other:?}"),
                }
            }
        }
        assert!(got == body);
    }
    assert!(!server.is_closed() && client.failed().is_none());
}

/// The same bytes one at a time give the same events.
#[test]
fn an_answer_in_pieces_is_the_same_answer() {
    let mut bytes = bytes_of(&[head(1, &status("200"), false), data(1, 10, false), Frame::Ping { ack: false, data: [3; 8] }, data(1, 0, true)]);
    // A block of fields in two frames, with a stream of another number behind it.
    bytes.extend(bytes_of(&[Frame::Unknown { kind: 200, flags: 0, stream: 9, payload: vec![1] }]));
    let mut whole = started(vec![], true);
    let events = whole.recv(&bytes);
    assert_eq!(events.len(), 3);
    let mut piecewise = started(vec![], true);
    let mut got = Vec::new();
    for one in &bytes {
        got.extend(piecewise.recv(&[*one]));
    }
    assert_eq!(got, events);
    let said = whole.take_output();
    assert_eq!(said, piecewise.take_output());
    assert_eq!(frames(&said), [Frame::Ping { ack: true, data: [3; 8] }]);
}

#[test]
fn a_long_head_is_cut_into_frames_that_the_server_takes() {
    let mut client = client();
    let mut fields = request();
    fields.push(field("x-long", &"~".repeat(20_000)));
    client.open(&fields, true).unwrap();
    let said = client.take_output();
    let kinds: Vec<bool> = frames(&said).iter().filter_map(|f| match f {
        Frame::Headers { end_headers, .. } | Frame::Continuation { end_headers, .. } => Some(*end_headers),
        _ => None,
    }).collect();
    assert!(kinds.len() > 1 && kinds.iter().rev().skip(1).all(|end| !end) && kinds[kinds.len() - 1], "{kinds:?}");
    let mut server = conn::Connection::new(conn::Config::default()).unwrap();
    assert_eq!(server.recv(&said), [conn::Event::Request { stream: 1, headers: fields, end_stream: true }]);
}

#[test]
fn no_more_is_sent_than_the_windows_let_through() {
    let mut client = started(vec![(setting::INITIAL_WINDOW_SIZE, 100)], false);
    let body = [1u8; 300];
    assert_eq!(client.send_data(1, &body), 100);
    assert_eq!(client.send_data(1, &body[100..]), 0);
    client.recv(&bytes_of(&[Frame::WindowUpdate { stream: 1, increment: 50 }]));
    assert_eq!(client.send_data(1, &body[100..]), 50);
    // A smaller window takes back what was sent before: 150 went, so nothing goes until there is more than that.
    client.recv(&bytes_of(&[Frame::Settings { ack: false, params: vec![(setting::INITIAL_WINDOW_SIZE, 60)] }]));
    client.recv(&bytes_of(&[Frame::WindowUpdate { stream: 1, increment: 40 }]));
    assert_eq!(client.send_data(1, &body[150..]), 0);
    client.recv(&bytes_of(&[Frame::WindowUpdate { stream: 1, increment: 150 }]));
    assert_eq!(client.send_data(1, &body[150..]), 150);
    assert_eq!(client.send_data(1, &[1]), 0, "the stream was ended with the last byte");

    // The window of the connection is another one, and SETTINGS leave it as it is.
    let mut client = started(vec![(setting::INITIAL_WINDOW_SIZE, 1 << 20)], false);
    assert_eq!(client.send_data(1, &vec![0; 100_000]), 65_535);
    client.recv(&bytes_of(&[Frame::WindowUpdate { stream: 0, increment: 10 }]));
    assert_eq!(client.send_data(1, &vec![0; 34_465]), 10);
}

#[test]
fn no_stream_is_opened_that_the_server_has_no_room_for() {
    let mut client = started(vec![(setting::MAX_CONCURRENT_STREAMS, 1)], true);
    assert_eq!(client.open(&request(), true), None);
    client.recv(&bytes_of(&[head(1, &status("204"), true)]));
    assert_eq!(client.open(&request(), true), Some(3));
    // It goes away, and says that it looked at the first stream only.
    let events = client.recv(&bytes_of(&[Frame::GoAway { last_stream: 1, code: ErrorCode::NO_ERROR, debug: vec![] }]));
    let code = ErrorCode::NO_ERROR;
    assert_eq!(events, [Event::GoAway { last_stream: 1, code }, Event::Reset { stream: 3, code, processed: false }]);
    assert!(!client.has_room() && client.failed().is_none());

    let mut client = started(vec![], true);
    let code = ErrorCode::REFUSED_STREAM;
    assert_eq!(client.recv(&bytes_of(&[Frame::RstStream { stream: 1, code }])), [Event::Reset { stream: 1, code, processed: false }]);
}

#[test]
fn a_server_that_breaks_a_rule_of_the_connection_ends_it() {
    let protocol = ErrorCode::PROTOCOL_ERROR;
    let block = |end_headers| Frame::Headers { stream: 1, end_stream: false, end_headers, priority: None, block: vec![0x88] };
    let cases: Vec<(Vec<Frame>, ErrorCode)> = vec![
        (vec![Frame::PushPromise { stream: 1, end_headers: true, promised: 2, block: vec![0x82] }], protocol),
        (vec![Frame::Settings { ack: false, params: vec![(setting::ENABLE_PUSH, 1)] }], protocol),
        (vec![head(3, &status("200"), true)], protocol),
        (vec![head(2, &status("200"), true)], protocol),
        (vec![data(3, 1, true)], protocol),
        (vec![Frame::RstStream { stream: 3, code: protocol }], protocol),
        (vec![Frame::WindowUpdate { stream: 3, increment: 1 }], protocol),
        (vec![Frame::Continuation { stream: 1, end_headers: true, block: vec![0x88] }], protocol),
        (vec![block(false), data(1, 1, true)], protocol),
        (vec![block(false), Frame::Continuation { stream: 3, end_headers: true, block: vec![] }], protocol),
        (vec![Frame::WindowUpdate { stream: 0, increment: MAX_WINDOW }], ErrorCode::FLOW_CONTROL_ERROR),
        (vec![Frame::Headers { stream: 1, end_stream: false, end_headers: true, priority: None, block: vec![0x80] }], ErrorCode::COMPRESSION_ERROR),
    ];
    for (sent, code) in cases {
        let mut client = started(vec![], true);
        client.recv(&bytes_of(&sent));
        assert_eq!(client.failed(), Some(code), "{sent:?}");
        assert!(matches!(frames(&client.take_output()).last(), Some(Frame::GoAway { code: said, .. }) if *said == code), "{sent:?}");
        assert!(!client.has_room() && client.recv(&bytes_of(&[head(1, &status("200"), true)])).is_empty());
    }
    // The first frame has to be SETTINGS, and HTTP/1.1 is none.
    for first in [bytes_of(&[Frame::Ping { ack: false, data: [0; 8] }]), b"HTTP/1.1 400 Bad Request\r\n\r\n".to_vec()] {
        let mut client = client();
        client.recv(&first);
        assert!(client.failed().is_some());
    }
    // A block of fields without an end is not kept for ever.
    let mut client = started(vec![], true);
    client.recv(&bytes_of(&[block(false)]));
    let more = bytes_of(&[Frame::Continuation { stream: 1, end_headers: false, block: vec![0; 16_000] }]);
    for _ in 0..10 {
        client.recv(&more);
    }
    assert_eq!(client.failed(), Some(ErrorCode::ENHANCE_YOUR_CALM));
}

#[test]
fn an_error_of_one_stream_leaves_the_others() {
    let protocol = ErrorCode::PROTOCOL_ERROR;
    let cases: Vec<Vec<Frame>> = vec![
        vec![data(1, 1, false)],
        vec![head(1, &status("100"), true)],
        vec![head(1, &status("200"), false), head(1, &status("200"), false)],
    ];
    for sent in cases {
        let mut client = started(vec![], true);
        assert_eq!(client.open(&request(), true), Some(3));
        client.take_output();
        let events = client.recv(&bytes_of(&sent));
        assert_eq!(events.last(), Some(&Event::Reset { stream: 1, code: protocol, processed: true }), "{sent:?}");
        assert_eq!(frames(&client.take_output()).last(), Some(&Frame::RstStream { stream: 1, code: protocol }));
        // What still comes for the first one is dropped, and the other one gets its answer.
        assert_eq!(client.recv(&bytes_of(&[head(1, &status("200"), false), data(1, 5, true)])), []);
        let good = client.recv(&bytes_of(&[head(3, &status("200"), true)]));
        assert_eq!(good, [Event::Response { stream: 3, headers: status("200"), end_stream: true }]);
        assert!(client.failed().is_none());
    }
}

#[test]
fn a_server_that_sends_more_than_there_is_room_for_is_refused() {
    let config = Config { window: 65_535, ..Config::default() };
    let begin = || {
        let mut client = Connection::new(config).unwrap();
        client.recv(&bytes_of(&[Frame::Settings { ack: false, params: vec![] }]));
        client.open(&request(), true).unwrap();
        client.recv(&bytes_of(&[head(1, &status("200"), false)]));
        client.take_output();
        client
    };
    let pieces = |count: usize| bytes_of(&vec![data(1, 13_107, false); count]);
    // 65,535 bytes, of which nothing was given back.
    let mut client = begin();
    assert_eq!(client.recv(&pieces(5)).len(), 5);
    assert!(client.failed().is_none() && client.take_output().is_empty());
    client.recv(&bytes_of(&[data(1, 1, false)]));
    assert_eq!(client.failed(), Some(ErrorCode::FLOW_CONTROL_ERROR));

    let mut client = begin();
    client.recv(&pieces(5));
    client.release(1, 65_535);
    assert_eq!(frames(&client.take_output()), [Frame::WindowUpdate { stream: 0, increment: 65_535 }, Frame::WindowUpdate { stream: 1, increment: 65_535 }]);
    assert_eq!(client.recv(&pieces(5)).len(), 5);
    assert!(client.failed().is_none());
    // After a reset nobody uses the data that still comes, so its room goes back by itself.
    client.release(1, 65_535);
    client.reset(1, ErrorCode::CANCEL);
    for _ in 0..4 {
        assert_eq!(client.recv(&pieces(5)), []);
    }
    assert!(client.failed().is_none());
    assert!(Connection::new(Config { window: 65_534, ..Config::default() }).is_none());
}

#[test]
fn an_answer_that_comes_before_the_whole_body_stops_the_body() {
    let mut client = started(vec![(setting::INITIAL_WINDOW_SIZE, 10)], false);
    assert_eq!(client.send_data(1, &[0; 50]), 10);
    client.take_output();
    let events = client.recv(&bytes_of(&[head(1, &status("413"), true)]));
    assert_eq!(events, [Event::Response { stream: 1, headers: status("413"), end_stream: true }]);
    assert_eq!(frames(&client.take_output()), [Frame::RstStream { stream: 1, code: ErrorCode::CANCEL }]);
    assert_eq!(client.send_data(1, &[0; 40]), 0);
}
