### Added

- `client` speaks HTTP/2: `Options.http` chooses HTTP/1.1, HTTP/2, or what the server picks in the TLS handshake. `client::h2::Session` sends more than one request over one connection. `http2::client` is the client's side of a connection of RFC 9113, and opens no socket.
- `client::redirect::follow` follows redirects, up to a number that you give, and asks you before each step. `send` still follows none.
- Tests of `client` with a server of Node.js in another process: HTTP/1.1 with chunks, a connection that is used again, redirects, HTTP/2, and TLS 1.3 where the handshake picks the version.
