# `rattle-sqlite`

Pure-Rattle **SQLite 3 Binary File Format** (`"SQLite format 3\0"`) multi-page Table B-Tree database writer and zero-C-dependency `.sqlite` file reader (`sqlite_schema` catalog, Interior `0x05` & Leaf `0x0D` slotted B-Tree pages, 9-byte Huffman varints, and SQLite Record serial types).

## Features

- **100% Standard SQLite 3 On-Disk Format**: Produces and reads standard 4096-byte paged `.sqlite` database files interoperable with upstream `sqlite3`.
- **Table B-Tree Writer & Reader**: Automatic Leaf (`0x0D`) to Interior (`0x05`) Table B-Tree page splitting, full table scans in `rowid` order, and $O(\log N)$ `lookup_by_rowid` point queries.
- **Complete Record Codec**: Supports `NULL`, compact `0`/`1` integer constants, 8/16/24/32/48/64-bit big-endian twos-complement `INTEGER`s, IEEE-754 `REAL` (`f64`), UTF-8 `TEXT`, and `BLOB` values.

## License

Apache-2.0
