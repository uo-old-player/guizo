# `rattle-sbe`

**FIX Simple Binary Encoding (`SBE` 1.0/2.0)** and **Simple Open Framing Header (`SOFH`, `0xEB50`)** zero-copy low-latency financial market-data & order-entry wire codec written in 100% pure Rattle.

## Features

- **Standard 8-Byte SBE Message Header & 6-Byte SOFH Framing**: `SbeMessageHeader` (`blockLength`, `templateId`, `schemaId`, `version`) and streaming `SbeSofhFramer` (`0xEB50` little-endian SBE 1.0).
- **Schema Evolution (`actingBlockLength` & `actingVersion`)**: Forward- and backward-compatible root blocks, nested repeating groups (`GroupSizeEncoding`), fixed-width ASCII symbols, `SbeDecimal64`, and trailing `VarDataEncoding`.

## License

Apache-2.0
