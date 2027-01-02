// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// A server for the tests of `client`, written with nothing but Node: one port for HTTP/1.1, one for HTTP/2 without
// TLS, and one that speaks both over TLS. It prints the three ports on a line, and ends when its input does.
//
// Usage: node node.js [CERTIFICATE KEY]
'use strict';
const http = require('node:http');
const http2 = require('node:http2');
const fs = require('node:fs');

const connections = new WeakMap();
let count = 0;
const known = (socket) => {
  if (!connections.has(socket)) connections.set(socket, { number: ++count, requests: 0 });
  return connections.get(socket);
};

const answer = (request, response) => {
  const two = request.httpVersionMajor === 2;
  const connection = known(two ? request.stream.session : request.socket);
  connection.requests += 1;
  const { pathname, search } = new URL(request.url, 'http://localhost');
  const parts = [];
  request.on('data', (part) => parts.push(part));
  request.on('end', () => {
    const body = Buffer.concat(parts);
    const text = (status, said, headers = {}) => {
      response.writeHead(status, { 'content-type': 'text/plain', ...headers });
      response.end(said);
    };
    const [, first, second] = pathname.split('/');
    if (first === 'version') return text(200, request.httpVersion);
    if (first === 'connection') return text(200, `${connection.number} ${connection.requests}`);
    // What came, with the fields in the order of their names.
    if (first === 'echo') {
      const fields = Object.entries(request.headers).filter(([name]) => !name.startsWith(':'));
      const head = fields.map(([name, value]) => `${name}: ${value}\n`).sort().join('');
      const from = two ? request.authority : request.headers.host;
      return text(200, `${request.method} ${request.url} ${from}\n${head}\n${body}`);
    }
    // Every byte of the body, turned around, so that nothing that was sent can come back by chance.
    if (first === 'back') return text(200, Buffer.from(body).reverse(), { 'content-length': body.length });
    if (first === 'large') return text(200, Buffer.alloc(Number(second), 'guizo '));
    // Three pieces with a wait before each. HTTP/1.1 sends them in chunks, with a trailer.
    if (first === 'pieces') {
      const head = { 'content-type': 'text/plain' };
      if (!two) head.trailer = 'x-sum';
      response.writeHead(200, head);
      ['one ', 'two ', 'three'].forEach((piece, at) => setTimeout(() => {
        response.write(piece);
        if (at === 2) {
          response.addTrailers({ 'x-sum': '3' });
          response.end();
        }
      }, 20 * at));
      return undefined;
    }
    if (first === 'early') {
      if (two) response.stream.additionalHeaders({ ':status': 103, link: '</a>' });
      else response.writeEarlyHints({ link: '</a>' });
      return text(200, 'after a hint');
    }
    // /moved/STATUS?PLACE
    if (first === 'moved') return text(Number(second), 'moved', { location: decodeURIComponent(search.slice(1)) });
    if (first === 'round') return text(302, 'round', { location: '/round' });
    if (first === 'nothing') {
      response.writeHead(204);
      return response.end();
    }
    if (first === 'cut') {
      response.writeHead(200, { 'content-length': 100 });
      response.write('half');
      return setTimeout(() => (two ? response.stream.close(http2.constants.NGHTTP2_INTERNAL_ERROR) : response.socket.destroy()), 20);
    }
    return text(404, 'no such page');
  });
};

const servers = [http.createServer(answer), http2.createServer(answer)];
if (process.argv.length > 3) {
  const [cert, key] = process.argv.slice(2).map((name) => fs.readFileSync(name));
  servers.push(http2.createSecureServer({ cert, key, allowHTTP1: true, minVersion: 'TLSv1.3' }, answer));
}
const ports = servers.map((server) => new Promise((done) => {
  server.listen(0, '127.0.0.1', () => done(server.address().port));
}));
Promise.all(ports).then((found) => console.log(found.join(' ')));
process.stdin.on('end', () => process.exit(0)).resume();
