# Libraries for programs

These libraries are tested, not proved. There are 80, and 4,737 of their tests pass with Guizo: common formats, HTTP and what is around it, encryption and TLS 1.3, databases, pages and whole apps, accounts and sessions, logs and jobs, and services of the clouds. [An app with accounts](#an-app-with-accounts) made of them is one file of 2.5 MB. All but `allocations`, `breaks`, `mcp`, `mmap`, `model`, `normalization`, `regex-lite`, `restart`, `retry`, `terminal`, `ui-window`, `watch`, `world`, `xml` and `zip` come from [Open Rattle](https://github.com/openrattleorg/rattle), another fork of Rattle, and its contributors wrote them.

They are ordinary Rust, in the part of the language that the compiler of Guizo takes, and use only the standard library. A program that uses one is built and not proved: nothing here has a contract, and `guizo prove` takes one crate. Where a comment in a source says that something is proved, it speaks of the origin, and nobody checked that here. For JSON with a proof, see [coilson](../programs/coilson/README.md).

They are EXPERIMENTAL. No person of this project has audited them, and most of them read what strangers send. AI agents of this project read `session`, `auth`, `openid`, `rpc`, `app` and those for services of the clouds before they came in. They found seven faults, and [each was corrected here](#following-the-origin). That is no audit.

**`crypto`, `tls` and `x509` are not for a secret that matters.** Nobody outside has reviewed them, here or in the origin. [What that means](#cryptography) is below: read it before you use them, or one of the many that use them. [`crates.txt`](crates.txt) says which do.

## What is here

Each crate is built from one source with two compilers, the published one of this project and `rustc`, and its tests run with both.

### Data and text

<!-- A list, because a table of these cells is wider than the page. Each item starts with: Library. -->

- **[`json`](json/src/lib.rs)**<br>**What it does:** JSON values, read and written. JSON Pointer, JSON Patch, and a part of JSON Schema<br>**Tests that pass with Guizo:** 111 · **With `rustc`:** 111<br>**Who wrote it:** noler-projects, PrivacyOnion, ABOY-lm, AlxcBTW, Cassian433, Sergey Romanov, Simon Driescher
- **[`number`](number/README.md)**<br>**What it does:** Exact decimal numbers, for money, and integers of any size. You choose how it rounds, and a text has a limit<br>**Tests that pass with Guizo:** 12 · **With `rustc`:** 12<br>**Who wrote it:** Open Rattle contributors, changed by this project
- **[`csv`](csv/src/lib.rs)**<br>**What it does:** CSV, read in pieces of any size and written<br>**Tests that pass with Guizo:** 43 · **With `rustc`:** 43<br>**Who wrote it:** PrivacyOnion, Farouk Umar, noler-projects
- **[`toml`](toml/src/lib.rs)**<br>**What it does:** A reader of TOML 1.0, for settings<br>**Tests that pass with Guizo:** 30 · **With `rustc`:** 30<br>**Who wrote it:** PrivacyOnion, noler-projects
- **[`xml`](xml/README.md)**<br>**What it does:** XML 1.0 with namespaces, read into a tree or piece by piece, and written. Refuses a DTD, so no entity grows and nothing is fetched, and says the line and the column of an error<br>**Tests that pass with Guizo:** 13 · **With `rustc`:** 13<br>**Who wrote it:** This project
- **[`datetime`](datetime/src/lib.rs)**<br>**What it does:** Dates, times, time zones and durations, and the date formats of the web<br>**Tests that pass with Guizo:** 38 · **With `rustc`:** 38<br>**Who wrote it:** PrivacyOnion, ABOY-lm, noler-projects, Farouk Umar, THEMAN, ybj14
- **[`compress`](compress/src/lib.rs)**<br>**What it does:** DEFLATE, gzip and zlib, both ways, with a limit on the output<br>**Tests that pass with Guizo:** 58 · **With `rustc`:** 58<br>**Who wrote it:** Farouk Umar, noler-projects, PrivacyOnion, David Niessen, Qsai Wolf
- **[`zip`](zip/README.md)**<br>**What it does:** ZIP archives, read and written. Refuses names that lead out of the folder, entries that share bytes, and more than the limits that you give<br>**Tests that pass with Guizo:** 12 · **With `rustc`:** 12<br>**Who wrote it:** This project
- **[`image`](image/src/lib.rs)**<br>**What it does:** Pictures in PNG, read and written, and made smaller in linear light. Turns the colours of an ICC profile into sRGB. A JPEG is refused as `Unsupported`<br>**Tests that pass with Guizo:** 31 · **With `rustc`:** 31<br>**Who wrote it:** David Niessen, Qsai Wolf, Farouk Umar
- **[`uuid`](uuid/src/lib.rs)**<br>**What it does:** Makes and reads UUIDs of the versions 4, 5 and 7 (RFC 9562)<br>**Tests that pass with Guizo:** 29 · **With `rustc`:** 29<br>**Who wrote it:** ABOY-lm, PrivacyOnion
- **[`regex-lite`](regex-lite/src/lib.rs)**<br>**What it does:** Regular expressions with groups, with and without names, `(?:..)`, `\b`, shortest match, `(?i)`, counts, `^` and `$`, all matches, and replacing them with a text or a function. A search takes time in the length of the pattern times the length of the text, and all matches of a text may take that once for each match. `(?i)`, `\d`, `\w`, `\s` and `\b` are those of ASCII, and there is no `\p{..}`, no look-around and no `\1`. `Captures` can't be indexed: use `get` or `name`<br>**Tests that pass with Guizo:** 87 · **With `rustc`:** 87<br>**Who wrote it:** Andrew Gallant and the contributors of [regex](https://github.com/rust-lang/regex)
- **[`normalization`](normalization/src/lib.rs)**<br>**What it does:** The four normalization forms of Unicode 17.0.0 (NFC, NFD, NFKC and NFKD), and whether a text is in one. Its tests read [a file of the Unicode Consortium](normalization/data/NormalizationTest.txt), so they run from this folder<br>**Tests that pass with Guizo:** 11 · **With `rustc`:** 11<br>**Who wrote it:** contributors of [unicode-normalization](https://github.com/unicode-rs/unicode-normalization), among them kwantam and Manish Goregaokar

### The web

<!-- A list, because a table of these cells is wider than the page. Each item starts with: Library. -->

- **[`http`](http/src/lib.rs)**<br>**What it does:** HTTP/1.1: reads requests, writes responses, and finds the function for a path. It opens no socket<br>**Tests that pass with Guizo:** 66 · **With `rustc`:** 66<br>**Who wrote it:** Alec Fritsch, noler-projects, PrivacyOnion, AlxcBTW, David Niessen, Schnuffel356, Sergey Romanov, ZeroTrustZein, ajvikram
- **[`http2`](http2/src/lib.rs)**<br>**What it does:** HTTP/2: header compression, frames, streams, and both sides of a connection. It opens no socket<br>**Tests that pass with Guizo:** 47 · **With `rustc`:** 47<br>**Who wrote it:** noler-projects, Farouk Umar, virp-mta, AlxcBTW
- **[`http3`](http3/src/lib.rs)**<br>**What it does:** QUIC and HTTP/3 for the side of a server: packets, lost ones sent again, streams, limits, and compressed headers. It opens no socket: `https` does. **Read [this](#cryptography) first**<br>**Tests that pass with Guizo:** 300 · **With `rustc`:** 300<br>**Who wrote it:** noler-projects, PrivacyOnion, ABOY-lm, Farouk Umar
- **[`server`](server/src/lib.rs)**<br>**What it does:** A web server for HTTP/1.1 and HTTP/2: limits on what a request may take, answers sent in pieces, a clean stop, and a mode for many connections on a few threads, which speaks HTTP/1.1 alone. `https` puts it behind TLS. **A function that panics ends the whole program**: see below<br>**Tests that pass with Guizo:** 163 · **With `rustc`:** 181<br>**Who wrote it:** noler-projects, AlxcBTW, Alec Fritsch, Farouk Umar, Simon Driescher, ABOY-lm, David Niessen, PrivacyOnion
- **[`mmap`](mmap/src/lib.rs)**<br>**What it does:** Maps a file or new memory into the program, to read and to write, with `mmap` of the C library. For Linux on 64 bits. `guizo/ci/stack.sh` links a program that uses it with the C library<br>**Tests that pass with Guizo:** 6 · **With `rustc`:** 6<br>**Who wrote it:** Dan Burkert, Yevhenii Reizner and the contributors of [memmap2](https://github.com/RazrFalcon/memmap2-rs)
- **[`restart`](restart/src/lib.rs)**<br>**What it does:** Runs a server in a worker process and starts a new one when it ends, so that a function that panics does not end the server. For Linux, and a program that uses it is built with `--unproved`<br>**Tests that pass with Guizo:** 3 · **With `rustc`:** 3<br>**Who wrote it:** Caio Figueirôa
- **[`https`](https/src/lib.rs)**<br>**What it does:** Puts `server` behind TLS 1.3, for HTTP/1.1, HTTP/2 and WebSocket, and serves HTTP/3 over UDP. One certificate, with a P-256 key. **A function that panics ends the whole program**, and **read [this](#cryptography) first**<br>**Tests that pass with Guizo:** 41 · **With `rustc`:** 41<br>**Who wrote it:** noler-projects, AlxcBTW, Farouk Umar, Simon Driescher
- **[`client`](client/src/lib.rs)**<br>**What it does:** Asks an HTTP/1.1 server for something and reads the answer, with a time limit and limits on its size. `https://` with TLS 1.3, for the roots that you give it. The client of WebSocket, a pool of connections, and a jar of cookies: [see below](#a-client-for-the-web)<br>**Tests that pass with Guizo:** 172 · **With `rustc`:** 173<br>**Who wrote it:** noler-projects, PrivacyOnion, AlxcBTW, Farouk Umar, Alec Fritsch, Schnuffel356, ajvikram, Simon Driescher
- **[`ws`](ws/src/lib.rs)**<br>**What it does:** WebSocket (RFC 6455): the opening, frames, messages and compression, for both sides of a connection. It opens no socket<br>**Tests that pass with Guizo:** 159 · **With `rustc`:** 159<br>**Who wrote it:** Farouk Umar, PrivacyOnion, Alec Fritsch, noler-projects, AlxcBTW
- **[`middleware`](middleware/src/lib.rs)**<br>**What it does:** Layers around the functions of `server`: CORS, gzip, a limit of requests for each client, and protection against requests forged by another site<br>**Tests that pass with Guizo:** 60 · **With `rustc`:** 61<br>**Who wrote it:** AlxcBTW, noler-projects, Alec Fritsch, David Niessen, ABOY-lm
- **[`files`](files/src/lib.rs)**<br>**What it does:** Serves a folder: the kind of each file, `ETag`, requests that ask for a file only if it changed, parts of a file, files compressed beforehand, and a page that lists a folder, if you ask for it. A path or a link never leads out of the folder. `server` sends its answers<br>**Tests that pass with Guizo:** 66 · **With `rustc`:** 66<br>**Who wrote it:** Alec Fritsch, akunito, Farouk Umar, PrivacyOnion, AlxcBTW, noler-projects, ABOY-lm, David Niessen, Simon Driescher
- **[`session`](session/src/lib.rs)**<br>**What it does:** Cookies, signed sessions, and a list of the sessions that are open, so that one can be ended. **Read [this](#cryptography) first**<br>**Tests that pass with Guizo:** 44 · **With `rustc`:** 44<br>**Who wrote it:** Alec Fritsch, AlxcBTW, PrivacyOnion, noler-projects
- **[`auth`](auth/src/lib.rs)**<br>**What it does:** Passwords kept as hashes, signed tokens, one-time codes, recovery codes, passkeys, and the checks of OAuth 2.0 and OpenID Connect. **Read [this](#cryptography) first**<br>**Tests that pass with Guizo:** 177 · **With `rustc`:** 177<br>**Who wrote it:** noler-projects, AlxcBTW, PrivacyOnion, Farouk Umar, David Niessen, ABOY-lm
- **[`openid`](openid/src/lib.rs)**<br>**What it does:** Signs people in at a provider of OpenID Connect, or at GitHub or Discord, from the button to a checked token. No test here spoke to a real provider. **Read [this](#cryptography) first**<br>**Tests that pass with Guizo:** 75 · **With `rustc`:** 75<br>**Who wrote it:** noler-projects, Farouk Umar
- **[`rpc`](rpc/src/lib.rs)**<br>**What it does:** Functions of the server that a client calls as if they were its own, with typed answers and errors, forms, streams of events, and files sent in parts<br>**Tests that pass with Guizo:** 40 · **With `rustc`:** 41<br>**Who wrote it:** noler-projects, ABOY-lm, AlxcBTW, Alec Fritsch, David Niessen, ajvikram
- **[`serverless`](serverless/src/lib.rs)**<br>**What it does:** Runs the functions of `server` on AWS Lambda, Azure Functions, Google Cloud or Oracle Cloud, and on Lambda@Edge beside a small script. No test here ran in one of those clouds<br>**Tests that pass with Guizo:** 21 · **With `rustc`:** 22<br>**Who wrote it:** noler-projects, ABOY-lm, Qsai Wolf, Farouk Umar

### Pages and apps

<!-- A list, because a table of these cells is wider than the page. Each item starts with: Library. -->

- **[`ui`](ui/src/lib.rs)**<br>**What it does:** Web pages as a tree of elements: HTML, the difference between two trees, styles<br>**Tests that pass with Guizo:** 91 · **With `rustc`:** 94<br>**Who wrote it:** noler-projects, PrivacyOnion, THEMAN, Farouk Umar, David Niessen, virp-mta, AlxcBTW, ethaenall, ABOY-lm
- **[`ui-state`](ui-state/src/lib.rs)**<br>**What it does:** An app as state and a view of it: signals, components, routes, forms, errors that stay in their part of the page, and the changes from one view to the next<br>**Tests that pass with Guizo:** 229 · **With `rustc`:** 235<br>**Who wrote it:** noler-projects, ethaenall, PrivacyOnion, THEMAN, ABOY-lm, AlxcBTW, Alec Fritsch, David Niessen, Qsai Wolf, pangpang778, ravageops
- **[`ui-primitives`](ui-primitives/src/lib.rs)**<br>**What it does:** The parts of a page, such as menus, dialogs, tables and fields, with the keyboard and for screen readers<br>**Tests that pass with Guizo:** 236 · **With `rustc`:** 236<br>**Who wrote it:** noler-projects, Farouk Umar, ABOY-lm, THEMAN, Fabian, Qsai Wolf, David Niessen
- **[`ui-charts`](ui-charts/src/lib.rs)**<br>**What it does:** Line, area, bar and pie charts, histograms and small lines as SVG, with a table for screen readers<br>**Tests that pass with Guizo:** 33 · **With `rustc`:** 33<br>**Who wrote it:** ABOY-lm, noler-projects, Fabian, Qsai Wolf
- **[`ui-web`](ui-web/src/lib.rs)**<br>**What it does:** The browser's side of a `ui-state` app: frames, events, and the script that touches the page. A browser runs an app as WebAssembly, which the compiler to download does not write: [see below](#a-counter-in-the-browser). `ui-live` works without it<br>**Tests that pass with Guizo:** 76 · **With `rustc`:** 76<br>**Who wrote it:** noler-projects, ethaenall, ABOY-lm, Qsai Wolf, pangpang778, Farouk Umar, Alec Fritsch, Schnuffel356
- **[`ui-live`](ui-live/src/lib.rs)**<br>**What it does:** A page that the server drives over a WebSocket. The app and its data stay on the server, and the browser gets a small script<br>**Tests that pass with Guizo:** 6 · **With `rustc`:** 7<br>**Who wrote it:** noler-projects, Alec Fritsch, Schnuffel356, AlxcBTW
- **[`ui-server`](ui-server/src/lib.rs)**<br>**What it does:** Whole pages of a `ui-state` app from the server, each with its own status<br>**Tests that pass with Guizo:** 8 · **With `rustc`:** 8<br>**Who wrote it:** noler-projects, AlxcBTW, Qsai Wolf
- **[`ui-pwa`](ui-pwa/src/lib.rs)**<br>**What it does:** The manifest and the service worker of a web app that people install, and that works offline<br>**Tests that pass with Guizo:** 9 · **With `rustc`:** 9<br>**Who wrote it:** Qsai Wolf, noler-projects, ABOY-lm
- **[`ui-terminal`](ui-terminal/src/lib.rs)**<br>**What it does:** Shows a `ui-state` app in a terminal, with the keyboard and the mouse<br>**Tests that pass with Guizo:** 62 · **With `rustc`:** 62<br>**Who wrote it:** noler-projects, Qsai Wolf
- **[`ui-window`](ui-window/src/lib.rs)**<br>**What it does:** Shows a `ui-state` app in a window on Linux. It speaks X11 by itself, and calls no code in C. It knows a part of CSS, and has no pictures, no scripts and no screen reader: [see below](#a-counter-in-a-window)<br>**Tests that pass with Guizo:** 13 · **With `rustc`:** 13<br>**Who wrote it:** the authors of [RPUI](https://github.com/avias8/rpui), Alex Butler, Raph Levien, and this project
- **[`ui-desktop`](ui-desktop/src/lib.rs)**<br>**What it does:** Shows a `ui-state` app in a window, with the web view of the system. For macOS and Windows: **on Linux `run` answers `Unsupported`**, and `ui-window` opens one. Its tests need no window<br>**Tests that pass with Guizo:** 59 · **With `rustc`:** 60<br>**Who wrote it:** noler-projects, Jay the Eternal, Qsai Wolf, pangpang778, ethaenall
- **[`assets`](assets/src/lib.rs)**<br>**What it does:** Gives each file of a site a name with a digest of its content, writes the names into style sheets and import maps, takes out of CSS and JavaScript what a browser does not need, and makes smaller copies of PNG pictures<br>**Tests that pass with Guizo:** 39 · **With `rustc`:** 39<br>**Who wrote it:** David Niessen, noler-projects, Alec Fritsch, ABOY-lm
- **[`app`](app/src/lib.rs)**<br>**What it does:** A command that starts a web app, serves its folder on this computer while you write it, writes the files for a host, and packs a program for macOS, Linux or Windows. `serve` answers no name but that of this computer<br>**Tests that pass with Guizo:** 60 · **With `rustc`:** 62<br>**Who wrote it:** noler-projects, David Niessen, PrivacyOnion, AlxcBTW
- **[`notes`](notes/src/lib.rs)**<br>**What it does:** An example, and not a library: an app with accounts, made of 12 of these. [See below](#an-app-with-accounts)<br>**Tests that pass with Guizo:** 40 · **With `rustc`:** 40<br>**Who wrote it:** AlxcBTW, noler-projects, Csaba Apagyi, David Niessen, ABOY-lm, Alec Fritsch

### Databases and saves

<!-- A list, because a table of these cells is wider than the page. Each item starts with: Library. -->

- **[`db`](db/src/lib.rs)**<br>**What it does:** A small SQL database in one file<br>**Tests that pass with Guizo:** 86 · **With `rustc`:** 86<br>**Who wrote it:** PrivacyOnion, noler-projects, tony-aikit, Ivan Magda, ABOY-lm
- **[`orm`](orm/src/lib.rs)**<br>**What it does:** Describes a table of `db` or of PostgreSQL as a struct, and reads and writes its rows with typed queries. A column of another table or a value of another type does not compile. No value enters the text of the SQL<br>**Tests that pass with Guizo:** 38 · **With `rustc`:** 41<br>**Who wrote it:** Csaba Apagyi
- **[`migrate`](migrate/src/lib.rs)**<br>**What it does:** Changes to the tables of `db` or PostgreSQL, applied once and in order<br>**Tests that pass with Guizo:** 25 · **With `rustc`:** 25<br>**Who wrote it:** AlxcBTW, Sergey Romanov
- **[`postgres`](postgres/src/lib.rs)**<br>**What it does:** A client of PostgreSQL: statements with parameters, transactions, COPY, notifications, a pool, and migrations. It signs in with SCRAM-SHA-256, over TLS 1.3 or over plain TCP: [see below](#a-client-for-postgresql)<br>**Tests that pass with Guizo:** 230 · **With `rustc`:** 230<br>**Who wrote it:** PrivacyOnion, AlxcBTW, Alec Fritsch, Farouk Umar, noler-projects, sizzlins, ABOY-lm
- **[`redis`](redis/src/lib.rs)**<br>**What it does:** A client of Redis: commands, pipelines, subscriptions, and the replies of RESP2 and RESP3. Over TLS 1.3, over a socket of the machine, or over plain TCP, where a password crosses the network readable. No test here spoke to a real Redis<br>**Tests that pass with Guizo:** 113 · **With `rustc`:** 113<br>**Who wrote it:** Farouk Umar, PrivacyOnion, Ivan Magda, noler-projects, ABOY-lm, Qsai Wolf
- **[`cloud-save`](cloud-save/src/lib.rs)**<br>**What it does:** The saves of an app for each person who signed in, in files of your server, and the routes that serve them. A save never takes the place of one that its device had not seen: both stay<br>**Tests that pass with Guizo:** 18 · **With `rustc`:** 18<br>**Who wrote it:** noler-projects, Schnuffel356, ABOY-lm

### Running a service

<!-- A list, because a table of these cells is wider than the page. Each item starts with: Library. -->

- **[`log`](log/src/lib.rs)**<br>**What it does:** Log lines in JSON, one line for each request, and the place of a request in a trace. A value marked `Secret` is not written<br>**Tests that pass with Guizo:** 29 · **With `rustc`:** 31<br>**Who wrote it:** Alec Fritsch, noler-projects, ABOY-lm
- **[`metrics`](metrics/src/lib.rs)**<br>**What it does:** Counters, gauges and histograms in the text format of Prometheus, and the answers that say if a server is alive and ready<br>**Tests that pass with Guizo:** 20 · **With `rustc`:** 22<br>**Who wrote it:** noler-projects, Alec Fritsch, AlxcBTW, PrivacyOnion
- **[`telemetry`](telemetry/src/lib.rs)**<br>**What it does:** Sends logs, traces and metrics to a collector of OpenTelemetry, over HTTP. The app never waits for it, and what is lost is counted<br>**Tests that pass with Guizo:** 18 · **With `rustc`:** 19<br>**Who wrote it:** noler-projects, Farouk Umar, Schnuffel356, ABOY-lm, Jay the Eternal
- **[`jobs`](jobs/src/lib.rs)**<br>**What it does:** Work in the background: a queue that tries again, times as cron writes them, and a queue in a file that outlives the program<br>**Tests that pass with Guizo:** 26 · **With `rustc`:** 28<br>**Who wrote it:** ABOY-lm, PrivacyOnion, noler-projects, Qsai Wolf, Farouk Umar, Schnuffel356, THEMAN
- **[`retry`](retry/README.md)**<br>**What it does:** Tries again after waits that double and are drawn at random, limits the calls in a time, for all or for each key, and shares a few connections among many tasks<br>**Tests that pass with Guizo:** 19 · **With `rustc`:** 19<br>**Who wrote it:** This project
- **[`mail`](mail/src/lib.rs)**<br>**What it does:** Writes a message with its parts and files, and sends it by SMTP, over TLS 1.3 if you ask for it. No test here spoke to a real mail server. **Read [this](#cryptography) first**<br>**Tests that pass with Guizo:** 103 · **With `rustc`:** 103<br>**Who wrote it:** Farouk Umar, Simon Driescher, PrivacyOnion, akunito, noler-projects
- **[`deploy`](deploy/src/lib.rs)**<br>**What it does:** Writes the files that container hosts ask for, such as `fly.toml` and those of Kubernetes, from one description of an app<br>**Tests that pass with Guizo:** 17 · **With `rustc`:** 17<br>**Who wrote it:** noler-projects, David Niessen
- **[`publish-site`](publish-site/src/lib.rs)**<br>**What it does:** Sends a folder to object storage, only the files that changed, and a page after what it names<br>**Tests that pass with Guizo:** 12 · **With `rustc`:** 12<br>**Who wrote it:** noler-projects

### Services of others

<!-- A list, because a table of these cells is wider than the page. Each item starts with: Library. -->

- **[`object-store`](object-store/src/lib.rs)**<br>**What it does:** Puts, gets and deletes objects in a store that speaks as Amazon S3 does, and signs addresses that work for a time<br>**Tests that pass with Guizo:** 48 · **With `rustc`:** 48<br>**Who wrote it:** noler-projects, PrivacyOnion, Qsai Wolf, AlxcBTW
- **[`google-storage`](google-storage/src/lib.rs)**<br>**What it does:** Puts, gets and deletes objects in Google Cloud Storage, and gets the tokens for it<br>**Tests that pass with Guizo:** 26 · **With `rustc`:** 26<br>**Who wrote it:** noler-projects, Qsai Wolf
- **[`secret-store`](secret-store/src/lib.rs)**<br>**What it does:** Reads a secret from the store of AWS, Google Cloud, Azure or Oracle Cloud. The value is in no error and no `Debug` text<br>**Tests that pass with Guizo:** 21 · **With `rustc`:** 21<br>**Who wrote it:** noler-projects, ABOY-lm
- **[`aws`](aws/src/lib.rs)**<br>**What it does:** One signed request to a service of AWS, for `cloud-db` and `cloud-jobs`<br>**Tests that pass with Guizo:** 11 · **With `rustc`:** 11<br>**Who wrote it:** noler-projects, Qsai Wolf, ABOY-lm
- **[`cloud-db`](cloud-db/src/lib.rs)**<br>**What it does:** Reads and writes items of DynamoDB<br>**Tests that pass with Guizo:** 11 · **With `rustc`:** 11<br>**Who wrote it:** noler-projects, ABOY-lm
- **[`cloud-jobs`](cloud-jobs/src/lib.rs)**<br>**What it does:** Jobs in a queue of Amazon SQS, and the check that a request comes from Google Cloud Scheduler<br>**Tests that pass with Guizo:** 11 · **With `rustc`:** 12<br>**Who wrote it:** noler-projects, ABOY-lm
- **[`ai-models`](ai-models/src/lib.rs)**<br>**What it does:** Asks a service that hosts AI models, by the API of chat that many of them share, for a whole answer or for one in pieces. An answer that was cut off is an error<br>**Tests that pass with Guizo:** 16 · **With `rustc`:** 16<br>**Who wrote it:** ABOY-lm, ajvikram, noler-projects

### Ciphers and certificates

<!-- A list, because a table of these cells is wider than the page. Each item starts with: Library. -->

- **[`crypto`](crypto/src/lib.rs)**<br>**What it does:** SHA-2, HMAC, HKDF, PBKDF2, ChaCha20-Poly1305, AES-GCM, X25519, ECDSA and ECDH with P-256, RSA signatures, checks of P-384 signatures, random bytes of the system, and SHA-1 for one-time codes. **Read [this](#cryptography) first**<br>**Tests that pass with Guizo:** 142 · **With `rustc`:** 142<br>**Who wrote it:** noler-projects, Alec Fritsch, Simon GAY, AlxcBTW
- **[`tls`](tls/src/lib.rs)**<br>**What it does:** TLS 1.3 and nothing older, for both sides of a connection, and the handshake of QUIC. `TlsStream` puts the side of the client over a socket. **Read [this](#cryptography) first**<br>**Tests that pass with Guizo:** 407 · **With `rustc`:** 408<br>**Who wrote it:** Farouk Umar, noler-projects, Alec Fritsch, AlxcBTW, ABOY-lm
- **[`x509`](x509/src/lib.rs)**<br>**What it does:** Reads certificates, and says if a chain leads to a root that you trust, for the name that you asked for. It does not ask if a certificate was revoked. **Read [this](#cryptography) first**<br>**Tests that pass with Guizo:** 137 · **With `rustc`:** 137<br>**Who wrote it:** AlxcBTW, Farouk Umar, noler-projects, ABOY-lm

### Tools for programmers

<!-- A list, because a table of these cells is wider than the page. Each item starts with: Library. -->

- **[`lsp`](lsp/src/lib.rs)**<br>**What it does:** A language server for programs, and an extension for VS Code: [see below](#a-language-server-for-programs)<br>**Tests that pass with Guizo:** 80 · **With `rustc`:** 80<br>**Who wrote it:** noler-projects, Qsai Wolf, ggerasimenkov
- **[`mcp`](mcp/README.md)**<br>**What it does:** A server of tools for AI agents, over the Model Context Protocol and standard input and output. Calls a function only with arguments that fit its schema<br>**Tests that pass with Guizo:** 10 · **With `rustc`:** 10<br>**Who wrote it:** This project, with four functions of `lsp`
- **[`docs`](docs/src/lib.rs)**<br>**What it does:** Writes a page for each module of a crate from its doc comments, as rustdoc does. `guizo doc` starts it, in an archive packed after v0.1.0-alpha.7<br>**Tests that pass with Guizo:** 20 · **With `rustc`:** 20<br>**Who wrote it:** noler-projects, Alec Fritsch
- **[`bindgen`](bindgen/src/lib.rs)**<br>**What it does:** Reads a C header and writes the declarations for a program that calls it<br>**Tests that pass with Guizo:** 17 · **With `rustc`:** 17<br>**Who wrote it:** noler-projects, Qsai Wolf, Simon Driescher
- **[`cbindgen`](cbindgen/src/lib.rs)**<br>**What it does:** Writes a C header for the functions that a crate exports, and names those that it leaves out<br>**Tests that pass with Guizo:** 18 · **With `rustc`:** 18<br>**Who wrote it:** noler-projects, Qsai Wolf
- **[`no-panic`](no-panic/src/lib.rs)**<br>**What it does:** Finds the places in a source file that can panic<br>**Tests that pass with Guizo:** 15 · **With `rustc`:** 15<br>**Who wrote it:** AlxcBTW, Qsai Wolf, noler-projects
- **[`watch`](watch/src/lib.rs)**<br>**What it does:** Tells when the files of a folder change, with `inotify` of Linux: made, written and closed, moved in or out, deleted, and when events were lost. Folders one by one, or whole trees.<br>**Tests that pass with Guizo:** 9 · **With `rustc`:** 9<br>**Who wrote it:** Caio Figueirôa
- **[`terminal`](terminal/src/lib.rs)**<br>**What it does:** What a terminal shows after a program wrote to it: rows, cursor, colours, the region that scrolls, the second screen, a limited history, a new size, and the screen as text with commands. It does not wrap lines again at a new size, and was not compared with xterm<br>**Tests that pass with Guizo:** 14 · **With `rustc`:** 14<br>**Who wrote it:** Jesse Luehrs ([vt100](https://github.com/doy/vt100-rust)), Joe Wilm, Christian Duerr and others ([vte](https://github.com/alacritty/vte))
- **[`model`](model/src/lib.rs)**<br>**What it does:** Goes through every state that a design can reach, and shows the shortest way to one that breaks a promise, a dead end, or a round that never comes to its end. Compares real code with its model, and says whether the answers that threads got could have come one after the other: [see its page](model/README.md)<br>**Tests that pass with Guizo:** 31 · **With `rustc`:** 31<br>**Who wrote it:** Caio Figueirôa
- **[`world`](world/src/lib.rs)**<br>**What it does:** Files, clock, environment and output as one value that a program is given, from the system or in memory. The one in memory fails at the call that you name, stops at any call as a power cut does, and keeps only what was synced. A loop repeats a test with each call failing in its turn: [see its page](world/README.md)<br>**Tests that pass with Guizo:** 19 · **With `rustc`:** 19<br>**Who wrote it:** Caio Figueirôa
- **[`allocations`](allocations/src/lib.rs)**<br>**What it does:** Counts what a piece of code allocates, and says when it is more than was agreed. The program that asks makes its allocator the global one: [see its page](allocations/README.md)<br>**Tests that pass with Guizo:** 10 · **With `rustc`:** 12<br>**Who wrote it:** Caio Figueirôa
- **[`breaks`](breaks/src/lib.rs)**<br>**What it does:** Runs a check against versions of a piece of code with a fault in each, and names those that the check lets pass: [see its page](breaks/README.md)<br>**Tests that pass with Guizo:** 10 · **With `rustc`:** 10<br>**Who wrote it:** Caio Figueirôa
- **[`foreign`](foreign/src/lib.rs)**<br>**What it does:** The calls to macOS and Windows that `crypto` and `ui-desktop` make there. **On Linux it is empty**, and has no test<br>**Who wrote it:** noler-projects, Jay the Eternal, Qsai Wolf

These numbers are of 2026-12-30, and those of `allocations`, `breaks`, `model` and `world` of the day after, on a machine of the project with Linux on x86-64, with Guizo v0.1.0-alpha.7 and `rustc` 1.100.1 (MEASURED). No test failed with either. [The workflow](../../.github/workflows/stack.yml) runs them all, and has not run since these versions came in: 26 older ones passed there in [run 52365515965](https://github.com/guizo-lang/guizo/actions/runs/52365515965) on 2026-12-28. The names are those of the commits that touched the `src` folder of each library, as the history of the origin has them, without its bots.

Where `rustc` runs more tests, the others carry a condition, `#[cfg(panic = "unwind")]`, which leaves them out of a build with Rattle. The origin put it on some, and this project on the rest. Most of them need a panic to be caught. Some start the test program again with words that only that of `rustc` knows, a few make a link to a folder, and two need the program to name its allocator. No other test ends in another way, or exists in one build only.

## A panic ends the server

With `rustc`, a function of `server` or `https` that panics costs one request: the client gets a 500, and the server goes on. In a program built with Guizo [nothing can catch a panic](missing/catch_unwind.rs), so one request that makes a function panic ends the program for everybody. Write each function to return an error, and give it to `server::fallible`, which answers 500 and keeps the server up. An index out of bounds, an `unwrap` and an overflow panic too. [`no-panic`](no-panic/src/lib.rs) finds such places in a source file. Have something start the program again if it ends. Or run the server under [`restart`](restart/src/lib.rs), which starts a new process in place of the one that ended.

## Cryptography

`crypto`, `tls` and `x509` are EXPERIMENTAL, and so is all that uses them. What stands behind them is tests, and no more:

- **No review.** No cryptographer has looked at them for the origin or for this project. Published designs were followed, and nothing in them is a new design.
- **No proof here.** The origin has proofs of nine parts of `crypto`, SHA-256 and ChaCha20-Poly1305 among them. They were not taken, so nobody checked them here.
- **Time can tell.** The code avoids branches and addresses that depend on a secret. Nobody measured it, and the compiler promises nothing about it.
- **Keys stay in memory.** Nothing wipes a key after its use.
- **TLS 1.3 only.** A server that has nothing newer than TLS 1.2 is refused.
- **Revoked certificates pass.** Nobody asks if a certificate was revoked.

So don't put them where somebody gains by breaking them, and don't guard with them what you can't lose. To learn, to try, and to talk to your own machines they serve.

What was tested: the vectors of the standards, of NIST and of [Wycheproof](https://github.com/C2SP/wycheproof), and a part of [x509-limbo](https://github.com/C2SP/x509-limbo). 15 of the tests of `tls` and 14 of `client` speak with a live OpenSSL 3, and with Guizo they do so for the first time here: in the origin only `rustc` builds them. Those of `https` ask it with `openssl` and with `curl`. HTTP/3 was asked by a client of the tests alone, and by no browser. Five mistakes were put in, one at a time, and a test failed for each: a tag compared but for its last byte, a tag of AES-GCM not compared, a `Finished` not checked, a name taken with an empty label, and a certificate taken after its last day.

## An app with accounts

[`notes`](notes/src/lib.rs) is the example of the origin: people sign up, sign in, and keep notes, on a page and by a JSON API. It uses 12 of these libraries, and its database is one file.

```sh
guizo/stack/build.sh guizo/stack/notes/src/main.rs notes notes session crypto https
./notes 127.0.0.1:8080
```

The build took 1.2 seconds, and the program is one static file of 2.5 MB (MEASURED on 2026-12-30). A test signs up, writes a note, tries a wrong password and a request of another site, and signs out, with both compilers. Without an address it listens on every address of the machine, so give it one.

[`live_counter`](examples/live_counter.rs) is a page whose app runs on the server. A click goes there over a WebSocket, and what changed in the view comes back. The browser gets two small scripts, and no WebAssembly:

```sh
guizo/stack/build.sh guizo/stack/examples/live_counter.rs live_counter http server ui ui-live ui-state
./live_counter
```

Edge showed it and counted its clicks on 2026-12-30, and a test clicks on it as the script does.

## A counter in a window

[`counter_window`](examples/counter_window.rs) is the same kind of app in a window on Linux:

```sh
guizo/stack/build.sh guizo/stack/examples/counter_window.rs counter_window ui ui-state ui-window
./counter_window
```

It needs a server of X11, which a desktop with Wayland has too, as XWayland. [`stack-window.sh`](../ci/stack-window.sh) opens it on a screen that is not real, clicks on both buttons with a mouse, and compares the pictures. On 2026-12-31 it passed with both compilers (MEASURED).

## A counter in the browser

[`counter_page`](examples/counter_page.rs) is an app that runs in the browser itself, as WebAssembly. The compiler to download does not write such a module yet: it takes one built from this repository, and a second program. [`stack-page.sh`](../ci/stack-page.sh) builds both the program and the page, and clicks on the button in Chrome. On 2026-12-31 the button counted to 1002 there. The module has 153,885 bytes, and 56,487 when compressed (MEASURED). No hosted run does this yet.

## A client for the web

[This example](examples/get_page.rs) asks for a page and prints it:

```sh
guizo/stack/build.sh guizo/stack/examples/get_page.rs get_page client tls
./get_page https://example.com/
```

It takes the roots of the system from `/etc/ssl/certs/ca-certificates.crt`, or those of the file that you name after the address. A server whose certificate leads to none of them, or is for another name, gets no request. A test asks a server that it starts, with the right root, with another root, and by another name. On 2026-12-29 the example also got the pages of example.com and of guizo-lang.org (MEASURED).

Without `Options::tls`, an address with `https://` is refused, and nothing is sent. What goes to `http://` anybody on the way can read and change. `send` follows no redirect: the caller gets the answer and decides. `redirect::follow` follows them, up to a number that you give, and asks you before each step.

`Options.http` chooses the version: HTTP/1.1, HTTP/2, or what the server picks in the TLS handshake. `h2::Session` keeps one HTTP/2 connection for more than one request. Tests speak with a server of Node.js in another process, in both versions, plain and over TLS 1.3.

`send` holds the whole answer, with one time limit for all of it and a limit for the size of the head and of the body. `open` is for an answer of any length: its time limit covers the exchange up to the head, then each read waits at most that long, and a body sent in chunks, or until the server closes, has no limit of size.

Its tests start a `server`, so a program built with `client` is built with `server` too.

## A client for PostgreSQL

With `Config::tls` the certificate of the server is always checked, against the roots that you give and the name of the host, before a password is sent. A server that has no TLS is then an error, and never a plain connection. Without it the connection is plain: keep that to one machine or to a private network.

The tests of `postgres` play the server themselves. On 2026-12-29 a program built with Guizo also spoke with PostgreSQL 18.7 over TLS 1.3, with the password bound to the certificate, and was refused with another root, by another name and with a wrong password (MEASURED). The suite of `orm` passed against that server too, without TLS. It asks a real one only when `ORM_POSTGRES` names it. The workflow `stack` starts PostgreSQL 18.7 and names it, for `orm` and for `migrate`.

## A language server for programs

An editor starts the program `lsp` and speaks the Language Server Protocol with it. It shows errors as you type, goes to a definition, shows a declaration with its contract and its comment, finds references, completes names, lists what a file declares, and renames. Only the errors come from the compiler. All else goes by names and scopes, and never by types, so it can offer more than one answer, and it refuses a rename that is not sure.

[The toolchain](../toolchain/README.md#in-your-editor) packed after v0.1.0-alpha.7 has it as `guizo lsp`, with what to write in Neovim, Helix and VS Code. With an earlier one, build it, and leave it where it can stay. That is not a folder of `~/.guizo`, which an update of the toolchain replaces whole:

```sh
mkdir -p ~/.local/bin
guizo/stack/build.sh guizo/stack/lsp/src/main.rs ~/.local/bin/guizo-lsp lsp
```

The words after `--` are the command that finds errors. With `guizo check .` these are the errors of the compiler and of the proofs. Open the folder of the crate, the one that has `src`, because `guizo check` takes the name of the crate from it.

For Neovim 0.11, in `init.lua`:

```lua
vim.filetype.add({ extension = { rt = "rattle" } })
vim.lsp.config("guizo", { cmd = { vim.fn.expand("~/.local/bin/guizo-lsp"), "--", "guizo", "check", "." }, filetypes = { "rattle" }, root_markers = { "src" } })
vim.lsp.enable("guizo")
```

For VS Code, start it with `code --extensionDevelopmentPath=$PWD/guizo/stack/lsp/editor FOLDER`, where `$PWD` is this repository, and put these in your own settings, with the whole path of the program. Those of a workspace can't change them, so a folder that you open never chooses what runs:

```json
"rattle-lsp.path": "/path/to/guizo-lsp",
"rattle-lsp.check": ["guizo", "check", "."]
```

The command runs when typing pauses, in a copy of the folder that has the unsaved text. The copy is made of links, so a command that writes to a file of it writes to yours. `guizo check` writes to none. The first check of a crate proves all of it, and the next ones what changed.

Its sources are `.rt` files in Open Rattle, and `.rs` files here without the line that names the dialect, so that `rustc` builds them too.

What was changed here: a shell opens the file for what the command prints, because the library of v0.1.0-alpha.7 can't give a `File` to a `Command`. The copy has the name of your folder, and a path that comes again, so that `guizo check` finds what it kept. And a check that is stopped takes with it all that it started.

## Using them

You need [the toolchain](../toolchain/README.md) and a checkout of this repository. [`build.sh`](build.sh) builds a program with the libraries that you name, and checks no proof:

```sh
guizo/stack/build.sh guizo/stack/examples/csv_to_json.rs csv_to_json csv json
printf 'name,city\nAna,Recife\n' | ./csv_to_json
```

This prints `{"name":"Ana","city":"Recife"}`. [The example](examples/csv_to_json.rs) is 65 lines. A test builds it with both compilers and compares what they say, for good input and for bad.

[The other example](examples/serve_folder.rs) serves a folder, and has a WebSocket at `/echo` that sends back what it hears:

```sh
guizo/stack/build.sh guizo/stack/examples/serve_folder.rs serve_folder files http https server ws
./serve_folder guizo/docs
```

With a certificate it speaks TLS 1.3. This makes one for `localhost`, and `curl` trusts it for this one request:

```sh
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 2 -subj /CN=localhost \
  -addext subjectAltName=DNS:localhost -keyout key.pem -out chain.pem
./serve_folder guizo/docs 127.0.0.1:8443 chain.pem key.pem &
curl --cacert chain.pem https://localhost:8443/FEATURES.md
```

Its files are at the address that it prints. A test asks it for files over HTTP/1.1 and HTTP/2, for a part of one, for one outside of the folder, and for an echo. Over TLS, `curl` and [`get_page`](examples/get_page.rs) ask it, with the right root and with another one.

The first lines of `src/lib.rs` of each library say what it promises and where it stops. The origin has a longer page for each: they are in [its folder `stack`](https://github.com/openrattleorg/rattle/tree/bb6e3cf11ffa11708186ffb9928490b528d508d2/stack), at the commit that was taken.

## What was taken and what was not

Open Rattle has 67 crates there at that commit, and 64 are here. The first came on 2026-12-25. Those that do cryptography, or use a crate that does, waited for a decision of this project, which came on 2026-12-29: they may come in, as experiments, with [what that means](#cryptography) said. The rest came on 2026-12-30. A crate comes in only if it builds, all of its tests pass, and the same holds for what it uses.

Outside of `crypto` no crate has a cipher or random numbers of its own, and one has a cryptographic hash. `ws` has a SHA-1, in [`src/sha1.rs`](ws/src/sha1.rs), because RFC 6455 makes the first answer of a server with it. That answer shows that the server read the request, and protects nothing. SHA-1 is broken, so the module is private to the crate, and nothing outside it can call it. The random numbers that a client of `ws` needs come from its caller: `client` gives them. `compress` has the checksums of its formats, CRC-32 and Adler-32, and `db` and `ui` have FNV-1a. In `db` it finds a damaged file, and not one that somebody changed on purpose. In `ui` it makes names. `google-storage` has CRC-32C, which that service asks for. Some tests make their input with a generator that starts from a fixed number.

| What | Why it is not here |
|---|---|
| JPEG, in `image` and `assets` | All of its tests pass. It says that it follows the code of libjpeg step by step, and names no licence of libjpeg. A person has to look at that first. A JPEG of a site is written as it is. |
| `gpu`, `gpu-core` | They need a card and its driver, and no machine of this project has shown that they work. |
| `db-proofs` | A model of parts of `db`, with its proofs. `db` does not use it, and no proof was taken with these. |
| What the origin wrote in its own dialect since 2026-12-27 | From [the next commit](https://github.com/openrattleorg/rattle/commit/b51e5cf41) on, its sources use words that `rustc` does not take, and that the compiler to download does not take either. |

[`runtime`](runtime/README.md), for asynchronous programs, came in by itself, with a page of its own, and `server` uses it. One of its tests fails here, because nothing can catch a panic, and that page says what follows from it.

## What the compiler lacks

Each program in [`missing/`](missing) is the smallest one that shows something that `rustc` takes and Guizo doesn't. A test asks for the same answer each time, so the day that the compiler to download learns one, the test says so.

<!-- A list, because a table of these cells is wider than a phone. Each item starts with: Program. -->

- **[function_type_id.rs](missing/function_type_id.rs)**<br>**What Guizo says:** It builds, and two functions that name the same function get two ids<br>**What Open Rattle did:** [Commit e675a650](https://github.com/openrattleorg/rattle/commit/e675a6501864145c9c67866738bf25a109310b82) made these types `Any`, and says that two bodies do not share one yet
- **[catch_unwind.rs](missing/catch_unwind.rs)**<br>**What Guizo says:** It builds, and the panic ends the program<br>**What Open Rattle did:** Nothing: a panic ends the program there too

## Following the origin

<!-- A list, because a table of these cells is wider than the page. -->

- **Origin**<br>[openrattleorg/rattle](https://github.com/openrattleorg/rattle), folder `stack`
- **Commit**<br>`bb6e3cf11ffa11708186ffb9928490b528d508d2` of 2026-12-27, and another one for the libraries that `LATER` names in [`take.py`](take.py)
- **Licence**<br>Apache-2.0, with the origin's [LICENSE](LICENSE). Copyright 2026 Open Rattle contributors. `allocations`, `breaks`, `mcp`, `model`, `restart`, `retry`, `watch`, `world`, `xml` and `zip` were written here, and their licence is that of this project. `mmap` is adapted from [memmap2](https://github.com/RazrFalcon/memmap2-rs) 0.9.12 at commit `4692b056b327aa08dace3a7e345a99e4cff77534`, under MIT or Apache-2.0: the two texts are in [its folder](mmap). Copyright (c) 2015 Dan Burkert, (c) 2020 Yevhenii Reizner. `normalization` is from another origin, under MIT or Apache-2.0, and its data under the Unicode License v3: the three texts are in [its folder](normalization). `regex-lite` is from [rust-lang/regex](https://github.com/rust-lang/regex), version 0.1.9 at commit `0c07fae444adf0802d84455e689f1143d2dd7790`, under MIT or Apache-2.0: the two texts are in [its folder](regex-lite). Copyright (c) 2014 The Rust Project Developers. `terminal` is from vt100, under MIT, and vte, under Apache-2.0 or MIT, with widths from Open Rattle and screens of fleetmates, under MIT, in which `/home/` became `/work/`: the texts are in [its folder](terminal). `ui-window` is from RPUI and ab_glyph_rasterizer, under Apache-2.0, with letters of font8x8, under MIT: that text is in [its folder](ui-window).
- **What was changed**<br>Each source starts with a note of where it came from and of what was changed in it. [`take.py`](take.py) has every change, word by word. They are of these kinds:
  - **Faults, corrected.** `app serve` answered to any name that leads to 127.0.0.1, so a page of another site could read the folder: now it answers to the names of this computer. `openid` could use keys of a provider that were too old, after it failed to get new ones. The `Debug` text of a cookie of `session` showed its value. `object-store`, `mail` and `ai-models` put text of the server in an error as it came, line breaks and all. One slow file of `rpc` held up those of everybody.
  - **One id for one component.** `ui-state` knows a component by the type of its function, and [Guizo gives that type two ids](missing/function_type_id.rs). It compares the name too.
  - **No JPEG**, in `image` and `assets`, with tests that say so.
  - **Tests left to `rustc`**, as said above. Two tests of `https` take what OpenSSL 3.0 prints too, and `number`, `regex-lite` and `terminal` say in their folders what they changed.
  - **Comments** after made-up addresses, which a check of this project asks for, and two addresses moved out of a longer text, and in `crypto` one that says that nothing is proved here.
  - **`lsp`**, as [its part of this page](#a-language-server-for-programs) says.

  The proof of the text of the SQL in `orm` was not taken: `orm/src/sql.rt` is here because a test compares it with the code.

[`take.py`](take.py) writes the files from a checkout of the origin, with their notes. With `--check` it compares every file, and the workflow [`stack`](../../.github/workflows/stack.yml) does that on each run. A pull request may change a library here before the origin does, or in another way. [`ahead.txt`](ahead.txt) names those files with the pull request, `take.py --ahead` writes that, and such a file is not compared. To take a newer commit, change `COMMIT` there, or the commit of one library in `LATER`, run it, and run the tests.
