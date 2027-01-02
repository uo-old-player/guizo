// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `ureq` 3 against a server of its own. For Guizo, `from-cargo` puts a stand-in in its place.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::time::Duration;

use ureq::config::{AutoHeaderValue, IpFamily};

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
            let (mut length, mut seen) = (0, Vec::new());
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
                if !header.starts_with("host:") {
                    seen.push(header);
                }
            }
            let mut body = vec![0; length];
            from.read_exact(&mut body).unwrap();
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
                "/loop" => ("302 Found", "Location: /loop\r\n", String::new()),
                "/json" => ("200 OK", "Content-Type: application/json\r\n", r#"{"name":"a","count":3}"#.to_string()),
                "/big" => ("200 OK", "", "0123456789".repeat(20_000)),
                "/slow" => {
                    std::thread::sleep(Duration::from_secs(3));
                    ("200 OK", "", String::new())
                }
                "/half" => {
                    let _ = to.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\nhalf.");
                    std::thread::sleep(Duration::from_secs(3));
                    return;
                }
                _ => ("200 OK", "X-Two: b\r\n", format!("{first}\n{}\n{}", seen.join("\n"), String::from_utf8_lossy(&body))),
            };
            let head = format!("HTTP/1.1 {status}\r\n{more}Content-Length: {}\r\nConnection: close\r\n\r\n", answer.len());
            let _ = to.write_all(head.as_bytes());
            let _ = to.write_all(answer.as_bytes());
        });
    }
}

fn show(port: u16, done: Result<ureq::http::Response<ureq::Body>, ureq::Error>) {
    let text = match done {
        Ok(mut response) => {
            let status = response.status();
            match response.body_mut().read_to_string() {
                Ok(body) => format!("{status} {}\n{body}", status.as_u16()),
                Err(why) => format!("{status}: {why}"),
            }
        }
        Err(why) => format!("error: {why} {}", passing(&why)),
    };
    println!("{}", text.replace(&port.to_string(), "PORT"));
}

fn passing(error: &ureq::Error) -> bool {
    matches!(
        error,
        ureq::Error::StatusCode(408 | 416 | 429 | 500..=599)
            | ureq::Error::Io(_)
            | ureq::Error::Protocol(_)
            | ureq::Error::HostNotFound
            | ureq::Error::ConnectionFailed
    )
}

fn agent(status_as_error: bool) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .http_status_as_error(status_as_error)
        .build()
        .into()
}

fn read_part(agent: &ureq::Agent, url: String) -> Result<Vec<u8>, ureq::Error> {
    let mut response = agent.get(url).config().timeout_global(Some(Duration::from_millis(400))).build().call()?;
    let length = response.body().content_length();
    let mut reader = response.body_mut().with_config().limit(1 << 20).reader();
    let (mut all, mut buffer) = (Vec::new(), [0; 64]);
    println!("length {length:?}");
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => return Ok(all),
            Ok(n) => all.extend_from_slice(&buffer[..n]),
            Err(why) => return Err(ureq::Error::from(why)),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    std::thread::spawn(move || serve(listener));
    let base = format!("http://127.0.0.1:{port}");
    let url = |path: &str| format!("{base}{path}");
    let strict = agent(true);
    let lax = agent(false);
    let bare: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_recv_response(Some(Duration::from_secs(5)))
        .user_agent(AutoHeaderValue::None)
        .ip_family(IpFamily::Ipv4Only)
        .max_redirects(3)
        .build()
        .new_agent();
    let named: ureq::Agent = ureq::Agent::config_builder().user_agent("proof/1").build().into();

    show(port, strict.get(url("/echo")).header("authorization", format!("Bearer {}", 1)).call());
    show(port, bare.get(&url("/echo")).header("accept-encoding", "identity").call());
    show(port, named.put(url("/echo")).header("content-type", "application/json").send(&b"[1]"[..]));
    show(port, named.post(&url("/echo")).send("some text"));
    show(port, named.post(&url("/echo")).send(String::from("a string")));
    show(port, named.post(&url("/echo")).send_empty());
    show(port, named.post(&url("/echo")).send_form([("a", "1 2"), ("b", "=&")]));
    show(port, named.post(&url("/echo")).send_json(Note { name: "n".into(), count: 1 }));
    show(port, named.delete(url("/echo")).query("q", "a b&c").call());
    show(port, ureq::get(&url("/echo")).call());
    show(port, strict.get(&url("/missing")).call());
    show(port, lax.get(&url("/missing")).call());
    show(port, strict.get(&url("/moved")).call());
    show(port, bare.get(&url("/loop")).call());
    show(port, ureq::get("http://127.0.0.1:1/x").call());
    show(port, ureq::get("http://no-such-host.invalid/x").call());
    show(port, ureq::get("ftp://127.0.0.1/x").call());
    show(port, ureq::get(url("/gzip")).call());
    let secure = plain();
    show(secure, ureq::get(format!("https://127.0.0.1:{secure}/x")).call());
    show(port, ureq::get("not a url").call());
    show(port, strict.get(url("/slow")).config().timeout_global(Some(Duration::from_millis(300))).build().call());

    let note: Note = strict.get(url("/json")).call()?.body_mut().read_json()?;
    println!("{note:?}");
    let wrong = strict.get(url("/echo")).call()?.body_mut().read_json::<Note>();
    println!("{}", wrong.unwrap_err());

    let mut response = strict.get(url("/big")).call()?;
    let status = response.status();
    println!("{} {} {:?}", status.is_success(), status == 200, response.body().content_length());
    let two = strict.get(url("/echo")).call()?;
    let header = two.headers().get("X-TWO").and_then(|value| value.to_str().ok());
    println!("{header:?} {}", two.headers().get("none").is_some());
    for (name, value) in two.headers().iter() {
        if name.as_str() == "x-two" {
            println!("{name}: {value:?}");
        }
    }
    let over = response.body_mut().with_config().limit(1000).read_to_vec();
    println!("{}", over.unwrap_err());
    println!("{}", strict.get(url("/big")).call()?.body_mut().with_config().limit(1 << 20).read_to_vec()?.len());
    let mut start = String::new();
    strict.get(url("/big")).call()?.into_body().into_reader().take(12).read_to_string(&mut start)?;
    println!("{start}");

    let cut = read_part(&strict, url("/half")).map_err(|why| (passing(&why), why.to_string()));
    println!("{cut:?}");
    println!("{:?}", read_part(&strict, url("/json")).map(|body| body.len()).map_err(|why| why.to_string()));

    for body in [Vec::new(), b"by request".to_vec()] {
        let builder = ureq::http::Request::builder().method("POST").uri(url("/echo")).header("x-n", "1");
        let answer = if body.is_empty() {
            builder.body(()).map_err(io::Error::other).and_then(|r| bare.run(r).map_err(io::Error::other))
        } else {
            builder.body(body).map_err(io::Error::other).and_then(|r| bare.run(r).map_err(io::Error::other))
        };
        show(port, Ok(answer?));
    }
    let refused = ureq::http::Request::builder().method("a b").uri(url("/")).body(());
    println!("{}", refused.map(|_| ()).unwrap_err());

    let threads: Vec<_> = (0..4)
        .map(|n| {
            let (agent, url) = (strict.clone(), url(&format!("/echo?t={n}")));
            std::thread::spawn(move || agent.get(&url).call().map(|r| r.status().as_u16()))
        })
        .collect();
    for thread in threads {
        println!("{}", thread.join().unwrap()?);
    }
    Ok(())
}
