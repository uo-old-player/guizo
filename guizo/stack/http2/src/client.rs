// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project, for the library `http2` of Open Rattle
// (https://github.com/openrattleorg/rattle), which has no such file at commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2.

//! The client's side of one HTTP/2 connection (RFC 9113): bytes in, events and bytes out. `conn` is the server's
//! side, by Open Rattle, and this is written after it: the same frames, the same HPACK, and the same way to be used.
//!
//! Pure: the caller writes what `take_output` returns, reads the socket into `recv`, opens a stream for each request
//! with `open`, and sends its body with `send_data`.
//!
//! What it keeps, tested in `client_tests.rs`:
//! - the first frame of the server is SETTINGS, and a server that pushes, or that says it may, is refused;
//! - an answer is a head, then data, then at most one block of trailers, which ends it. Data before the head, a second
//!   head and an interim answer (1xx) that ends the stream are errors of that stream;
//! - no more is sent than the two windows of the server let through, and a server that sends more than ours is refused;
//! - header blocks are decoded also for a stream that was reset, so that the HPACK tables stay in step, and data for
//!   such a stream is counted and given back;
//! - after a GOAWAY no stream is opened, and those that the server says it did not look at end with `processed: false`.

use std::collections::BTreeMap;

use crate::frame::{self, setting, ErrorCode, Frame, FrameError, DEFAULT_MAX_FRAME_SIZE, MAX_WINDOW};
use crate::hpack::{Decoder, Encoder, Header, DEFAULT_TABLE_SIZE};
use crate::stream::DEFAULT_WINDOW;

/// What this client says in its SETTINGS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// What the server may send on one stream, and on all of them, before the caller gives room back with `release`.
    /// From 65,535 to 2^31 - 1.
    pub window: u32,
    pub max_header_list_size: u32,
}

impl Default for Config {
    fn default() -> Config {
        Config { window: 1 << 20, max_header_list_size: 64 << 10 }
    }
}

/// What the server did, in the order it did it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// An answer with a status of 1xx. The final one is still to come.
    Interim { stream: u32, headers: Vec<Header> },
    /// The head of the final answer.
    Response { stream: u32, headers: Vec<Header>, end_stream: bool },
    /// Bytes of the body. Give them back with `release` once they are used.
    Data { stream: u32, data: Vec<u8>, end_stream: bool },
    /// Trailers, which end the answer.
    Trailers { stream: u32, headers: Vec<Header> },
    /// The stream is over without its answer: the server reset it, or this side did after an error on it.
    /// `processed` is false when the server says that it did nothing of the request, so that it can be sent again.
    Reset { stream: u32, code: ErrorCode, processed: bool },
    /// The server takes no more streams.
    GoAway { last_stream: u32, code: ErrorCode },
}

struct Stream {
    /// What may still be sent. SETTINGS can take it below zero (section 6.9.2).
    send: i64,
    /// What the server may still send.
    recv: i64,
    /// Bytes that `release` gave back and no WINDOW_UPDATE has said yet.
    owed: u32,
    sent_end: bool,
    got_head: bool,
}

struct Pending {
    stream: u32,
    end_stream: bool,
    block: Vec<u8>,
}

pub struct Connection {
    config: Config,
    input: Vec<u8>,
    output: Vec<u8>,
    settings_seen: bool,
    pending: Option<Pending>,
    decoder: Decoder,
    encoder: Encoder,
    /// Those whose answer is not whole yet.
    streams: BTreeMap<u32, Stream>,
    /// The number of the stream that is opened next.
    next: u32,
    send: i64,
    recv: i64,
    owed: u32,
    peer_window: u32,
    peer_max_frame_size: u32,
    peer_max_streams: u32,
    going_away: bool,
    failed: Option<ErrorCode>,
}

const PROTOCOL: FrameError = FrameError::Connection(ErrorCode::PROTOCOL_ERROR);

impl Connection {
    /// A connection with the preface and its SETTINGS queued. `None` when the window is out of range.
    pub fn new(config: Config) -> Option<Connection> {
        if !(DEFAULT_WINDOW..=MAX_WINDOW).contains(&config.window) {
            return None;
        }
        let mut c = Connection {
            config,
            input: Vec::new(),
            output: frame::PREFACE.to_vec(),
            settings_seen: false,
            pending: None,
            decoder: Decoder::new(DEFAULT_TABLE_SIZE, config.max_header_list_size as usize),
            encoder: Encoder::new(true),
            streams: BTreeMap::new(),
            next: 1,
            send: i64::from(DEFAULT_WINDOW),
            recv: i64::from(config.window),
            owed: 0,
            peer_window: DEFAULT_WINDOW,
            peer_max_frame_size: DEFAULT_MAX_FRAME_SIZE,
            peer_max_streams: u32::MAX,
            going_away: false,
            failed: None,
        };
        let params = vec![
            (setting::ENABLE_PUSH, 0),
            (setting::INITIAL_WINDOW_SIZE, config.window),
            (setting::MAX_HEADER_LIST_SIZE, config.max_header_list_size),
        ];
        c.queue(&Frame::Settings { ack: false, params });
        // SETTINGS say nothing of the window of the connection (section 6.9.2).
        let extra = config.window - DEFAULT_WINDOW;
        if extra > 0 {
            c.queue(&Frame::WindowUpdate { stream: 0, increment: extra });
        }
        Some(c)
    }

    /// Bytes to write to the socket.
    pub fn take_output(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.output)
    }

    /// Why the connection failed, once it did. What is left of the output says so to the server.
    pub fn failed(&self) -> Option<ErrorCode> {
        self.failed
    }

    /// Whether another stream can be opened now.
    pub fn has_room(&self) -> bool {
        self.failed.is_none() && !self.going_away && self.next <= MAX_WINDOW && (self.streams.len() as u32) < self.peer_max_streams
    }

    /// Opens a stream with the head of a request, and gives its number. `None` when `has_room` is false.
    pub fn open(&mut self, headers: &[Header], end_stream: bool) -> Option<u32> {
        if !self.has_room() {
            return None;
        }
        let stream = self.next;
        self.next += 2;
        let (send, recv) = (i64::from(self.peer_window), i64::from(self.config.window));
        self.streams.insert(stream, Stream { send, recv, owed: 0, sent_end: end_stream, got_head: false });
        let mut block = Vec::new();
        self.encoder.encode(headers, &mut block);
        let max = self.peer_max_frame_size as usize;
        let count = block.len().div_ceil(max).max(1);
        let mut at = 0;
        for i in 0..count {
            let end = block.len().min(at + max);
            let (part, end_headers) = (block[at..end].to_vec(), i + 1 == count);
            if i == 0 {
                self.queue(&Frame::Headers { stream, end_stream, end_headers, priority: None, block: part });
            } else {
                self.queue(&Frame::Continuation { stream, end_headers, block: part });
            }
            at = end;
        }
        Some(stream)
    }

    /// Sends as much of `data` as the windows let through, and says how much went. The stream ends with the last byte.
    /// What is left goes with another call, once the server has made room. Nothing goes on a stream that is over.
    pub fn send_data(&mut self, stream: u32, data: &[u8]) -> usize {
        let max = self.peer_max_frame_size as usize;
        let mut frames = Vec::new();
        let mut sent = 0;
        if let Some(s) = self.streams.get_mut(&stream) {
            while !s.sent_end {
                let room = s.send.min(self.send).max(0) as usize;
                let length = (data.len() - sent).min(room).min(max);
                let end_stream = sent + length == data.len();
                if length == 0 && !end_stream {
                    break;
                }
                s.send -= length as i64;
                self.send -= length as i64;
                s.sent_end = end_stream;
                frames.push(Frame::Data { stream, end_stream, data: data[sent..sent + length].to_vec() });
                sent += length;
            }
        }
        for one in &frames {
            self.queue(one);
        }
        sent
    }

    /// Gives back the room of bytes of a `Data` event, so that the server can send more.
    pub fn release(&mut self, stream: u32, count: u32) {
        // Half a window at a time, and not a frame for each piece.
        let enough = self.config.window / 2;
        self.owed += count;
        if self.owed >= enough {
            let increment = std::mem::take(&mut self.owed);
            self.recv += i64::from(increment);
            self.queue(&Frame::WindowUpdate { stream: 0, increment });
        }
        let mut increment = 0;
        if let Some(s) = self.streams.get_mut(&stream) {
            s.owed += count;
            if s.owed >= enough {
                increment = std::mem::take(&mut s.owed);
                s.recv += i64::from(increment);
            }
        }
        if increment > 0 {
            self.queue(&Frame::WindowUpdate { stream, increment });
        }
    }

    /// Ends a stream before its answer is whole. A stream that is over stays as it is.
    pub fn reset(&mut self, stream: u32, code: ErrorCode) {
        if self.streams.remove(&stream).is_some() {
            self.queue(&Frame::RstStream { stream, code });
        }
    }

    /// Says to the server that this client is done.
    pub fn go_away(&mut self) {
        self.going_away = true;
        self.queue(&Frame::GoAway { last_stream: 0, code: ErrorCode::NO_ERROR, debug: Vec::new() });
    }

    fn queue(&mut self, f: &Frame) {
        frame::encode(f, &mut self.output);
    }

    /// Reads what arrived from the socket and returns what the server did.
    pub fn recv(&mut self, bytes: &[u8]) -> Vec<Event> {
        let mut events = Vec::new();
        if self.failed.is_some() {
            return events;
        }
        self.input.extend_from_slice(bytes);
        let mut at = 0;
        while self.failed.is_none() {
            // The size of a frame that this client did not raise.
            match frame::decode(&self.input[at..], DEFAULT_MAX_FRAME_SIZE) {
                Ok(Some((f, used))) => {
                    at += used;
                    if let Err(e) = self.handle(f, (used - frame::HEADER_LEN) as u32, &mut events) {
                        self.error(e, &mut events);
                    }
                }
                Ok(None) => break,
                Err(e) => {
                    let head = [self.input[at], self.input[at + 1], self.input[at + 2]];
                    let length = u32::from_be_bytes([0, head[0], head[1], head[2]]) as usize;
                    // The block of a HEADERS frame was not decoded, so the tables are out of step.
                    let e = if self.input[at + 3] == 0x1 { PROTOCOL } else { e };
                    self.error(e, &mut events);
                    if self.input.len() - at < frame::HEADER_LEN + length {
                        break;
                    }
                    at += frame::HEADER_LEN + length;
                }
            }
        }
        self.input.drain(..at);
        events
    }

    fn error(&mut self, e: FrameError, events: &mut Vec<Event>) {
        match e {
            FrameError::Connection(code) => {
                self.queue(&Frame::GoAway { last_stream: 0, code, debug: Vec::new() });
                self.failed = Some(code);
            }
            FrameError::Stream(stream, code) => {
                if self.streams.contains_key(&stream) {
                    self.reset(stream, code);
                    events.push(Event::Reset { stream, code, processed: true });
                }
            }
        }
    }

    /// Whether this client has not opened `stream`. The server opens none, since it may not push.
    fn is_idle(&self, stream: u32) -> bool {
        stream % 2 == 0 || stream >= self.next
    }

    fn handle(&mut self, f: Frame, flow_len: u32, events: &mut Vec<Event>) -> Result<(), FrameError> {
        if !self.settings_seen && !matches!(f, Frame::Settings { ack: false, .. }) {
            return Err(PROTOCOL);
        }
        if let Some(mut p) = self.pending.take() {
            let Frame::Continuation { stream, end_headers, block } = f else { return Err(PROTOCOL) };
            if stream != p.stream {
                return Err(PROTOCOL);
            }
            p.block.extend_from_slice(&block);
            if p.block.len() > self.config.max_header_list_size as usize + DEFAULT_MAX_FRAME_SIZE as usize {
                return Err(FrameError::Connection(ErrorCode::ENHANCE_YOUR_CALM));
            }
            if end_headers {
                return self.headers(p.stream, p.end_stream, &p.block, events);
            }
            self.pending = Some(p);
            return Ok(());
        }
        match f {
            Frame::Headers { stream, end_stream, end_headers, block, .. } => {
                if self.is_idle(stream) {
                    return Err(PROTOCOL);
                }
                if end_headers {
                    return self.headers(stream, end_stream, &block, events);
                }
                self.pending = Some(Pending { stream, end_stream, block });
                Ok(())
            }
            Frame::Data { stream, end_stream, data } => self.data(stream, end_stream, data, flow_len, events),
            Frame::Settings { ack: false, params } => self.settings(params),
            Frame::WindowUpdate { stream: 0, increment } => {
                self.send += i64::from(increment);
                if self.send > i64::from(MAX_WINDOW) { Err(FrameError::Connection(ErrorCode::FLOW_CONTROL_ERROR)) } else { Ok(()) }
            }
            Frame::WindowUpdate { stream, increment } => {
                if self.is_idle(stream) {
                    return Err(PROTOCOL);
                }
                if let Some(s) = self.streams.get_mut(&stream) {
                    s.send += i64::from(increment);
                    if s.send > i64::from(MAX_WINDOW) {
                        return Err(FrameError::Stream(stream, ErrorCode::FLOW_CONTROL_ERROR));
                    }
                }
                Ok(())
            }
            Frame::RstStream { stream, code } => {
                if self.is_idle(stream) {
                    return Err(PROTOCOL);
                }
                if self.streams.remove(&stream).is_some() {
                    // Section 8.7: a refused stream was not looked at.
                    events.push(Event::Reset { stream, code, processed: code != ErrorCode::REFUSED_STREAM });
                }
                Ok(())
            }
            Frame::GoAway { last_stream, code, .. } => {
                self.going_away = true;
                events.push(Event::GoAway { last_stream, code });
                let above: Vec<u32> = self.streams.keys().copied().filter(|stream| *stream > last_stream).collect();
                for stream in above {
                    self.streams.remove(&stream);
                    events.push(Event::Reset { stream, code, processed: false });
                }
                Ok(())
            }
            Frame::Ping { ack: false, data } => {
                self.queue(&Frame::Ping { ack: true, data });
                Ok(())
            }
            // It said that nothing may be pushed, and a CONTINUATION follows a block that is not whole.
            Frame::PushPromise { .. } | Frame::Continuation { .. } => Err(PROTOCOL),
            Frame::Settings { ack: true, .. } | Frame::Ping { ack: true, .. } | Frame::Priority { .. } | Frame::Unknown { .. } => Ok(()),
        }
    }

    fn settings(&mut self, params: Vec<(u16, u32)>) -> Result<(), FrameError> {
        self.settings_seen = true;
        for (id, value) in params {
            match id {
                // Never more than the default, so the server does not choose what this side holds.
                setting::HEADER_TABLE_SIZE => self.encoder.set_max_table_size((value as usize).min(DEFAULT_TABLE_SIZE)),
                setting::ENABLE_PUSH if value != 0 => return Err(PROTOCOL),
                setting::MAX_CONCURRENT_STREAMS => self.peer_max_streams = value,
                setting::INITIAL_WINDOW_SIZE => {
                    let by = i64::from(value) - i64::from(self.peer_window);
                    self.peer_window = value;
                    for s in self.streams.values_mut() {
                        s.send += by;
                        if s.send > i64::from(MAX_WINDOW) {
                            return Err(FrameError::Connection(ErrorCode::FLOW_CONTROL_ERROR));
                        }
                    }
                }
                setting::MAX_FRAME_SIZE => self.peer_max_frame_size = value,
                _ => {}
            }
        }
        self.queue(&Frame::Settings { ack: true, params: Vec::new() });
        Ok(())
    }

    fn headers(&mut self, stream: u32, end_stream: bool, block: &[u8], events: &mut Vec<Event>) -> Result<(), FrameError> {
        // First, also for a stream that is over: the table has to stay in step with the server's.
        let headers = self.decoder.decode(block).map_err(|_| FrameError::Connection(ErrorCode::COMPRESSION_ERROR))?;
        let Some(s) = self.streams.get_mut(&stream) else { return Ok(()) };
        let interim = headers.iter().any(|h| h.name == b":status" && h.value.len() == 3 && h.value[0] == b'1');
        let wrong = if s.got_head { !end_stream } else { interim && end_stream };
        if wrong {
            return Err(FrameError::Stream(stream, ErrorCode::PROTOCOL_ERROR));
        }
        if s.got_head {
            events.push(Event::Trailers { stream, headers });
        } else if interim {
            events.push(Event::Interim { stream, headers });
        } else {
            s.got_head = true;
            events.push(Event::Response { stream, headers, end_stream });
        }
        if end_stream {
            self.ended(stream);
        }
        Ok(())
    }

    /// The answer is whole. A body that is still on its way is of no use then (section 8.1).
    fn ended(&mut self, stream: u32) {
        if let Some(s) = self.streams.remove(&stream) {
            if !s.sent_end {
                self.queue(&Frame::RstStream { stream, code: ErrorCode::CANCEL });
            }
        }
    }

    fn data(&mut self, stream: u32, end_stream: bool, data: Vec<u8>, flow_len: u32, events: &mut Vec<Event>) -> Result<(), FrameError> {
        if self.is_idle(stream) {
            return Err(PROTOCOL);
        }
        let too_much = ErrorCode::FLOW_CONTROL_ERROR;
        self.recv -= i64::from(flow_len);
        if self.recv < 0 {
            return Err(FrameError::Connection(too_much));
        }
        let Some(s) = self.streams.get_mut(&stream) else {
            self.release(stream, flow_len);
            return Ok(());
        };
        s.recv -= i64::from(flow_len);
        let wrong = if s.recv < 0 { Some(too_much) } else if !s.got_head { Some(ErrorCode::PROTOCOL_ERROR) } else { None };
        if let Some(code) = wrong {
            self.release(0, flow_len);
            return Err(FrameError::Stream(stream, code));
        }
        // Nobody gets the padding, so its room goes back now.
        let padding = flow_len - data.len() as u32;
        if padding > 0 {
            self.release(stream, padding);
        }
        events.push(Event::Data { stream, data, end_stream });
        if end_stream {
            self.ended(stream);
        }
        Ok(())
    }
}
