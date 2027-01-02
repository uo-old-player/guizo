# rattle-tsdb

Pure-Rattle columnar **Time-Series Storage & Compression Engine** implementing **Facebook Gorilla (VLDB 2015)** delta-of-delta timestamp encoding and IEEE-754 XOR floating-point bit-packing, inverted label/tag indexing, and time-bucketed OHLC / statistical downsampling rollups.

## Features

- **Lossless Gorilla Bit-Stream Codec (`GorillaChunkEncoder`, `GorillaChunkDecoder`)**: Compresses regular telemetry and financial tick `(timestamp_ms, f64)` streams down to ~1.4–3 bytes per sample while preserving exact 64-bit IEEE-754 bit patterns.
- **Inverted Label Index (`TsdbEngine`)**: Prometheus-style `(metric, sorted_tags)` series registry with fast multi-tag intersection queries.
- **Time-Bucketed Rollups (`RollupBucket`)**: Single-pass `count`, `first` (open), `max` (high), `min` (low), `last` (close), `sum`, and `avg` downsampling over arbitrary `[start_ms, end_ms]` windows.

## License

Apache-2.0
