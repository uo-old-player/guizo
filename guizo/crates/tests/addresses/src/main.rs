// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `socket2`: options of a socket, reading and writing in parts, and the address of a path.

use socket2::{Domain, MaybeUninitSlice, Protocol, SockAddr, Socket, TcpKeepalive, Type};
use std::io::{IoSliceMut, Read, Write};
use std::mem::MaybeUninit;
use std::net::SocketAddr;
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let listener = Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP))?;
    listener.set_reuse_address(true)?;
    let any: SocketAddr = "127.0.0.1:0".parse().unwrap();
    listener.bind(&any.into())?;
    listener.listen(4)?;
    println!("{} {:?}", listener.reuse_address()?, listener.local_addr()?.as_socket().map(|a| a.ip()));

    let mut client = Socket::new(Domain::IPV4, Type::STREAM, None)?;
    client.connect(&listener.local_addr()?)?;
    client.set_tcp_nodelay(true)?;
    client.set_read_timeout(Some(Duration::from_secs(5)))?;
    client.set_tcp_keepalive(&TcpKeepalive::new().with_time(Duration::from_secs(9)))?;
    println!("{} {:?} {:?}", client.tcp_nodelay()?, client.read_timeout()?, client.tcp_keepalive_time()?);
    let (mut server, from) = listener.accept()?;
    println!("{} {}", from.is_ipv4(), server.r#type()? == Type::STREAM);

    client.write_all(b"one two three")?;
    let (mut first, mut second) = ([0u8; 4], [0u8; 4]);
    let read = server.read_vectored(&mut [IoSliceMut::new(&mut first), IoSliceMut::new(&mut second)])?;
    println!("{read} {:?} {:?}", first, std::str::from_utf8(&second));
    let mut rest = [0u8; 5];
    server.read_exact(&mut rest)?;
    println!("{:?}", std::str::from_utf8(&rest));
    server.write_all(b"back")?;
    let mut room = [MaybeUninit::<u8>::uninit(); 8];
    println!("{}", client.recv(&mut room)?);
    println!("{:?}", MaybeUninitSlice::new(&mut room[..2]));

    client.set_nonblocking(true)?;
    println!("{:?}", client.read(&mut first).map_err(|e| e.kind()));
    let path = SockAddr::unix("/tmp/some.socket")?;
    println!("{:?} {}", path.as_pathname(), path.is_unix());
    Ok(())
}
