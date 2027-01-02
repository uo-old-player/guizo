// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project, for the library `client` of Open Rattle
// (https://github.com/openrattleorg/rattle), which has no such file at commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2.

//! The client against a server that is not ours: Node, in a process of its own (`node.js` beside this file). Every
//! runner of CI has Node, so there it has to be found. Elsewhere the tests say that they ran nothing.

use super::tls::{make_ca, make_leaf, roots_of, why_not, Folder, Kind, When};
use crate::h2::Session;
use crate::pool::Pool;
use crate::redirect::follow;
use crate::request::Request;
use crate::{open, send, Error, Http, Options, Response};
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};

struct Node {
    child: Child,
    ports: Vec<u16>,
    folder: Folder,
}

impl Drop for Node {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Node {
    /// Starts the server, with a certificate if one is given: the names of its file and of the file of its key.
    fn start(folder: Folder, files: &[&str]) -> Option<Node> {
        std::fs::write(folder.0.join("node.js"), include_str!("node.js")).unwrap();
        let node = std::env::var("NODE").unwrap_or_else(|_| "node".to_string());
        let mut command = Command::new(node);
        command.arg("node.js").args(files).current_dir(&folder.0).stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                assert!(std::env::var_os("CI").is_none(), "CI must run the tests with Node, but: {error}");
                println!("skipped: node: {error}");
                return None;
            }
        };
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).unwrap();
        let ports: Vec<u16> = line.split_whitespace().map(|port| port.parse().unwrap()).collect();
        let node = Node { child, ports, folder };
        assert_eq!(node.ports.len(), if files.is_empty() { 2 } else { 3 }, "node says {line:?}");
        Some(node)
    }

    fn one(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.ports[0])
    }

    fn two(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.ports[1])
    }
}

fn get(url: &str, options: &Options) -> Result<Response, Error> {
    send(&Request::new("GET", url).unwrap(), options)
}

fn text(answer: Result<Response, Error>) -> String {
    let answer = answer.unwrap();
    assert_eq!(answer.status, 200);
    String::from_utf8(answer.body).unwrap()
}

fn over_two() -> Options {
    Options { http: Http::Two, ..Options::default() }
}

/// Bytes that are not the same twice in a row.
fn bytes(count: usize) -> Vec<u8> {
    (0..count).map(|i| (i * 31 + i / 251) as u8).collect()
}

#[test]
fn http_1_1_with_node() {
    let Some(node) = Node::start(Folder::new(), &[]) else { return };
    let options = Options::default();
    assert_eq!(text(get(&node.one("/version"), &options)), "1.1");

    // Chunks that come one after the other, with a trailer: read whole, and as they arrive.
    let pieces = get(&node.one("/pieces"), &options).unwrap();
    assert_eq!(pieces.header("transfer-encoding"), Some("chunked"));
    assert_eq!(pieces.body, b"one two three");
    let mut opened = open(&Request::new("GET", &node.one("/pieces")).unwrap(), &options).unwrap();
    let mut said = String::new();
    opened.body.read_to_string(&mut said).unwrap();
    assert_eq!(said, "one two three");

    let sent = bytes(300_000);
    let mut back = send(&Request::new("POST", &node.one("/back")).unwrap().body(&sent), &options).unwrap().body;
    back.reverse();
    assert!(back == sent, "the body came back as {} bytes", back.len());
    assert_eq!(text(get(&node.one("/early"), &options)), "after a hint");
    assert_eq!(get(&node.one("/nothing"), &options).unwrap().status, 204);
    assert!(get(&node.one("/cut"), &options).unwrap_err().is_cut_off());

    // The pool keeps one connection, and Node counts the requests on it. Without the pool each has its own.
    let pool = Pool::new(Default::default());
    let on = |path: &str| text(pool.send(&Request::new("GET", &node.one(path)).unwrap(), &options));
    let first = on("/connection");
    let number = first.strip_suffix(" 1").unwrap_or_else(|| panic!("{first}"));
    assert_eq!(on("/pieces"), "one two three");
    assert_eq!(on("/connection"), format!("{number} 3"));
    let (alone, other) = (text(get(&node.one("/connection"), &options)), text(get(&node.one("/connection"), &options)));
    assert!(alone.ends_with(" 1") && other.ends_with(" 1") && alone != other, "{alone}, {other}");
}

#[test]
fn http_2_with_node() {
    let Some(node) = Node::start(Folder::new(), &[]) else { return };
    let options = over_two();
    assert_eq!(text(get(&node.two("/version"), &options)), "2.0");

    // One connection for all that follows.
    let mut session = Session::connect(&node.two("/"), &options).unwrap();
    let mut ask = |method: &str, path: &str, body: &[u8]| {
        let request = Request::new(method, &node.two(path)).unwrap().header("X-Name", " a b ").unwrap();
        session.send(&request.header("Cookie", "a=1").unwrap().header("Keep-Alive", "5").unwrap().body(body), &options)
    };
    let port = node.ports[1];
    let head = "content-length: 5\ncookie: a=1\nx-name: a b\n";
    assert_eq!(text(ask("PUT", "/echo?a=b", b"hello")), format!("PUT /echo?a=b 127.0.0.1:{port}\n{head}\nhello"));
    assert_eq!(text(ask("GET", "/pieces", b"")), "one two three");
    assert_eq!(text(ask("GET", "/early", b"")), "after a hint");
    // More than a window of the server on the way there, and more than one of this client on the way back.
    let sent = bytes(700_000);
    let mut back = ask("POST", "/back", &sent).unwrap();
    assert_eq!(back.header("content-length"), Some("700000"));
    back.body.reverse();
    assert!(back.body == sent, "the body came back as {} bytes", back.body.len());
    assert_eq!(ask("GET", "/large/3000000", b"").unwrap().body.len(), 3_000_000);
    let head = ask("HEAD", "/large/1000", b"").unwrap();
    assert_eq!((head.status, head.body.len()), (200, 0));
    assert_eq!(ask("DELETE", "/nothing", b"").unwrap().status, 204);
    assert_eq!(ask("GET", "/none", b"").unwrap().status, 404);
    let count = text(ask("GET", "/connection", b""));
    assert!(count.ends_with(" 9"), "nine requests on one connection, and Node says {count}");

    let small = Options { max_body: 1000, ..over_two() };
    assert_eq!(get(&node.two("/large/1001"), &small), Err(Error::TooLarge("the body")));
    assert!(get(&node.two("/cut"), &options).unwrap_err().is_cut_off());
    // Each of the two servers knows one version only.
    assert!(get(&node.one("/version"), &options).is_err());
    assert!(get(&node.two("/version"), &Options::default()).is_err());
}

#[test]
fn https_with_node_picks_the_version_in_the_handshake() {
    if let Some(why) = why_not() {
        assert!(std::env::var_os("CI").is_none(), "CI must run the live OpenSSL tests, but {why}");
        println!("skipped: {why}");
        return;
    }
    let folder = Folder::new();
    let root = make_ca(&folder.0, "root", "Root");
    let other = make_ca(&folder.0, "other", "Other");
    let leaf = make_leaf(&folder.0, "leaf", Kind::P256, "DNS:localhost", When::Valid, &root);
    let Some(node) = Node::start(folder, &[&leaf.pem, &leaf.key]) else { return };
    let url = |path: &str| format!("https://localhost:{}{path}", node.ports[2]);
    let with = |http| Options { http, tls: Some(roots_of(&[&root])), ..Options::default() };
    assert_eq!(text(get(&url("/version"), &with(Http::One))), "1.1");
    assert_eq!(text(get(&url("/version"), &with(Http::Either))), "2.0");
    assert_eq!(text(get(&url("/version"), &with(Http::Two))), "2.0");
    let mut session = Session::connect(&url("/"), &with(Http::Two)).unwrap();
    for count in ["1", "2"] {
        let said = text(session.send(&Request::new("GET", &url("/connection")).unwrap(), &with(Http::Two)));
        assert_eq!(said.split(' ').nth(1), Some(count));
    }
    let unknown = Options { tls: Some(roots_of(&[&other])), ..with(Http::Either) };
    assert!(matches!(get(&url("/version"), &unknown), Err(Error::Tls(_))));
    assert_eq!(text(get(&url("/pieces"), &with(Http::Either))), "one two three");
    // A plain page may lead to a secure one, over another version of HTTP, and not the other way round.
    let from = Request::new("GET", &node.one(&format!("/moved/301?{}", url("/version")))).unwrap();
    let there = follow(&from, &with(Http::Either), 5, |_| true).unwrap();
    assert_eq!((there.response.body.as_slice(), there.redirects, there.url.secure), (&b"2.0"[..], 1, true));
    let back = Request::new("GET", &url(&format!("/moved/302?{}", node.one("/version")))).unwrap();
    assert!(matches!(follow(&back, &with(Http::Either), 5, |_| true), Err(Error::BadUrl(_))));
    assert!(node.folder.0.is_dir());
}

#[test]
fn redirects_with_node() {
    let Some(node) = Node::start(Folder::new(), &[]) else { return };
    let options = Options::default();
    let ask = |method: &str, path: &str| {
        let request = Request::new(method, &node.one(path)).unwrap().header("Authorization", "secret").unwrap();
        if method == "POST" { request.body(b"hello").header("Content-Type", "text/plain").unwrap() } else { request }
    };
    let go = |method: &str, path: &str| follow(&ask(method, path), &options, 3, |_| true);
    let here = format!("127.0.0.1:{}", node.ports[0]);

    // Two, each to a place that is said from where the last one was.
    let there = go("GET", "/moved/302?../moved/307%3F..%252Fecho").unwrap();
    assert_eq!((there.redirects, there.url.target.as_str()), (2, "/echo"));
    assert_eq!(there.response.body, format!("GET /echo {here}\nauthorization: secret\nconnection: close\nhost: {here}\n\n").as_bytes());
    // 303 turns a POST into a GET, and 308 does not.
    let there = go("POST", "/moved/303?/echo").unwrap().response.body;
    assert_eq!(there, format!("GET /echo {here}\nauthorization: secret\nconnection: close\nhost: {here}\n\n").as_bytes());
    let there = String::from_utf8(go("POST", "/moved/308?/echo").unwrap().response.body).unwrap();
    assert!(there.starts_with("POST /echo ") && there.contains("content-type: text/plain\n") && there.ends_with("\n\nhello"), "{there}");
    // Another port is another place, which gets no secret.
    let path = format!("/moved/302?http://localhost:{}/echo", node.ports[0]);
    let there = String::from_utf8(go("GET", &path).unwrap().response.body).unwrap();
    assert!(there.starts_with("GET /echo localhost:") && !there.contains("secret"), "{there}");

    assert_eq!(go("GET", "/round"), Err(Error::TooLarge("the redirects")));
    let refused = follow(&ask("GET", "/round"), &options, 3, |_| false).unwrap();
    assert_eq!((refused.response.status, refused.redirects), (302, 0));
    assert_eq!(send(&ask("GET", "/round"), &options).unwrap().status, 302);
}
