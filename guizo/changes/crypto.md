### Added

- Libraries for encryption (`crypto`), TLS 1.3 (`tls`) and certificates (`x509`), of Open Rattle, by Simon GAY, AlxcBTW, noler-projects, Farouk Umar, Alec Fritsch and ABOY-lm. They are EXPERIMENTAL: nobody has reviewed them, and they are tested, not proved. `guizo/stack/README.md` says what that means.
- `client` asks `https://` addresses, and has the client of WebSocket, a pool of connections and a jar of cookies. `redis` speaks TLS and takes subscriptions. The roots to trust come from the program.
- A client for PostgreSQL, `postgres`, by AlxcBTW, noler-projects, PrivacyOnion, Farouk Umar, Alec Fritsch, sizzlins and ABOY-lm, and `orm` over it. And `uuid`, by ABOY-lm and PrivacyOnion.
- A web server over TLS 1.3, `https`, for HTTP/1.1, HTTP/2, WebSocket and HTTP/3, by noler-projects, AlxcBTW, Farouk Umar, Simon.Driescher and Jay the Eternal, with `http3`, by noler-projects, PrivacyOnion, Farouk Umar and ABOY-lm. The example `serve_folder` takes a certificate and its key.
