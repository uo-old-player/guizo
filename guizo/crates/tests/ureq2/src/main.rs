// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `ureq` 2 against a server of its own. For Guizo, `from-cargo` puts a stand-in in its place.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, ToSocketAddrs};
use std::time::Duration;

/// A server with no TLS, for a client that asks for it.
fn plain() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let _ = stream.read(&mut [0; 4096]);
            let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n");
            while stream.read(&mut [0; 4096]).is_ok_and(|n| n > 0) {}
        }
    });
    port
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
struct Note {
    name: String,
    count: u32,
}

/// Answers each request with what it got, but for a few paths.
fn serve(listener: TcpListener) {
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        std::thread::spawn(move || {
            let mut from = BufReader::new(stream.try_clone().unwrap());
            let mut to = stream;
            let mut line = String::new();
            if from.read_line(&mut line).unwrap_or(0) == 0 {
                return;
            }
            let first = line.trim_end().to_string();
            let (mut length, mut chunked, mut seen) = (0, false, Vec::new());
            loop {
                line.clear();
                from.read_line(&mut line).unwrap();
                let header = line.trim_end().to_ascii_lowercase();
                if header.is_empty() {
                    break;
                }
                if let Some(n) = header.strip_prefix("content-length: ") {
                    length = n.parse().unwrap();
                }
                chunked |= header == "transfer-encoding: chunked";
                if !header.starts_with("host:") {
                    seen.push(header);
                }
            }
            let mut body = vec![0; length];
            from.read_exact(&mut body).unwrap();
            while chunked {
                line.clear();
                from.read_line(&mut line).unwrap();
                let size = usize::from_str_radix(line.trim_end(), 16).unwrap();
                let mut piece = vec![0; size + 2];
                from.read_exact(&mut piece).unwrap();
                chunked = size > 0;
                body.extend_from_slice(&piece[..size]);
            }
            let path = first.split(' ').nth(1).unwrap().to_string();
            let (status, more, answer) = match path.as_str() {
                "/gzip" => {
                    let body = b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x02\xff\x2b\x48\x4c\xce\x4e\x4d\x51\x28\xcf\x2f\x4a\x29\xd6\x51\x28\x40\xe2\x71\x01\x00\x14\x5d\x97\xb0\x1b\x00\x00\x00";
                    let head = format!("HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\r\n", body.len());
                    let _ = to.write_all(head.as_bytes());
                    let _ = to.write_all(body);
                    return;
                }
                "/missing" => ("404 Not Found", "", "nothing here".to_string()),
                "/moved" => ("302 Found", "Location: /missing\r\n", String::new()),
                "/see" => ("303 See Other", "Location: /echo?after=1\r\n", String::new()),
                "/loop" => ("302 Found", "Location: /loop\r\n", String::new()),
                "/json" => ("200 OK", "Content-Type: application/json\r\n", r#"{"name":"a","count":3}"#.to_string()),
                "/big" => ("200 OK", "", "0123456789".repeat(20_000)),
                "/slow" => {
                    std::thread::sleep(Duration::from_secs(3));
                    ("200 OK", "", String::new())
                }
                _ => ("200 OK", "X-Two: b\r\n", format!("{first}\n{}\n{}", seen.join("\n"), String::from_utf8_lossy(&body))),
            };
            let head = format!("HTTP/1.1 {status}\r\n{more}Content-Length: {}\r\nConnection: close\r\n\r\n", answer.len());
            let _ = to.write_all(head.as_bytes());
            let _ = to.write_all(answer.as_bytes());
        });
    }
}

struct OnlyFour;

impl ureq::Resolver for OnlyFour {
    fn resolve(&self, netloc: &str) -> std::io::Result<Vec<SocketAddr>> {
        Ok(netloc.to_socket_addrs()?.filter(SocketAddr::is_ipv4).collect())
    }
}

fn show(port: u16, done: Result<ureq::Response, ureq::Error>) {
    let port = port.to_string();
    let text = match done {
        Ok(response) => {
            let status = format!("{} {} {}", response.status(), response.status_text(), response.content_type());
            format!("{status}\n{}", response.into_string().unwrap())
        }
        Err(ureq::Error::Status(code, response)) => {
            let shown = format!("status {code} {}", response.get_url());
            format!("{shown}\n{}", response.into_string().unwrap())
        }
        Err(ureq::Error::Transport(why)) => format!("{:?} [{}] {why}", why.kind(), why.kind()),
    };
    println!("{}", text.replace(&port, "PORT"));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    std::thread::spawn(move || serve(listener));
    let base = format!("http://127.0.0.1:{port}");
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(10))
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(5))
        .user_agent("proof/1")
        .build();
    let url = |path: &str| format!("{base}{path}");

    show(port, agent.get(&url("/echo")).set("X-One", "a").set("x-one", "c").query("q", "a b&c").call());
    show(port, agent.clone().post(&url("/echo")).send_string("some text"));
    show(port, agent.post(&url("/echo")).send_bytes(b"some bytes"));
    show(port, agent.put(&url("/echo")).send_form(&[("a", "1 2"), ("b", "=&")]));
    show(port, agent.post(&url("/echo")).send(&b"read in chunks"[..]));
    show(port, agent.post(&url("/echo")).send_json(Note { name: "n".into(), count: 1 }));
    show(port, agent.post(&url("/echo")).send_json(ureq::serde_json::json!({"k": [1, 2]})));
    show(port, ureq::request("DELETE", &url("/echo")).timeout(Duration::from_secs(9)).call());
    show(port, ureq::get(&url("/missing")).call());
    show(port, agent.get(&url("/moved")).call());
    show(port, agent.post(&url("/see")).send_string("left behind"));
    show(port, agent.get(&url("/loop")).call());
    show(port, ureq::get(&url("/gzip")).call());
    let secure = plain();
    show(secure, ureq::get(&format!("https://127.0.0.1:{secure}/x")).call());
    show(port, agent.post(&url("/echo")).send_json(ureq::json!({"by": "macro"})));
    show(port, ureq::get("not a url").call());
    show(port, ureq::get("ftp://127.0.0.1/x").call());
    show(port, ureq::get("http://127.0.0.1:1/x").call());
    show(port, ureq::get(&url("/slow")).timeout(Duration::from_millis(300)).call().map(|_| unreachable!()));

    let note: Note = agent.get(&url("/json")).call()?.into_json()?;
    println!("{note:?}");
    let wrong = agent.get(&url("/moved")).call().map(|_| ()).unwrap_err();
    println!("{}", wrong.to_string().replace(&port.to_string(), "PORT"));
    println!("{:?} {}", wrong.kind(), wrong.into_response().is_some());
    let not_json = agent.get(&url("/echo")).call()?.into_json::<Note>().map_err(|why| (why.kind(), why.to_string()));
    println!("{not_json:?}");

    let response = agent.get(&url("/echo")).call()?;
    println!("{:?} {:?} {:?}", response.header("x-TWO"), response.header("none"), response.headers_names());
    let mut reader = response.into_reader();
    let mut start = [0; 8];
    reader.read_exact(&mut start)?;
    println!("{}", String::from_utf8_lossy(&start));
    let mut big = Vec::new();
    agent.get(&url("/big")).call()?.into_reader().take(150_001).read_to_end(&mut big)?;
    println!("{} {}", big.len(), big.iter().map(|byte| u64::from(*byte)).sum::<u64>());

    let made: ureq::Response = "HTTP/1.1 201 Made\r\nContent-Type: a/b; c=d\r\n\r\nbody".parse()?;
    println!("{} {} {}", made.status(), made.status_text(), made.content_type());
    println!("{}", made.into_string()?);

    let threads: Vec<_> = (0..4)
        .map(|n| {
            let (agent, url) = (agent.clone(), url(&format!("/echo?t={n}")));
            std::thread::spawn(move || agent.get(&url).call().unwrap().status())
        })
        .collect();
    for thread in threads {
        println!("{}", thread.join().unwrap());
    }

    let four = ureq::AgentBuilder::new().resolver(OnlyFour).build();
    let local = format!("http://localhost:{port}");
    show(port, four.get(&format!("{local}/echo")).set("Authorization", "secret").call());
    show(port, four.get(&format!("{local}/moved")).call());
    show(port, four.post(&format!("{local}/see")).set("Authorization", "secret").send_string("left behind"));
    show(port, four.get(&format!("{local}/loop")).call());
    let none = ureq::builder().resolver(|_: &str| Ok(Vec::new())).build();
    show(port, none.get(&format!("{local}/echo")).call());
    let fails = ureq::builder()
        .resolver(|netloc: &str| Err(std::io::Error::other(format!("no {netloc}"))))
        .build();
    show(port, fails.get(&format!("{local}/echo")).call());
    Ok(())
}
