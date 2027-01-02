# RFC 3284 VCDIFF Profile & Specification Decisions

This document defines the exact **0.2 profile** of [RFC 3284 (The VCDIFF Generic Differencing and Compression Data Format)](https://www.rfc-editor.org/rfc/rfc3284.html) implemented and proved by `rattle-vcdiff`.

## Supported profile for 0.2

- **Header:** Magic bytes `0xD6 0xC3 0xC4`, version byte `0x00`.
- **Hdr_Indicator:** Accept zero or `0x04` for an application header. Reject any other bits before reading the header length.
- **Windows:** One or more windows with `VCD_SOURCE` (`0x01`), `VCD_TARGET` (`0x02`), or no source segment (`0x00`). `VCD_ADLER32` (`0x04`) selects the xdelta3 checksum extension, independently of dictionary choice. Reject unknown bits before rejecting the conflicting source flags 3 and 7.
- **Delta Indicator:** Require zero for uncompressed sections.
- **Default Code Table:** Full 256-entry RFC 3284 Section 5.6 default instruction table (single and paired `ADD`, `RUN`, `COPY` instructions).
- **Address Cache:** Default `s_near = 4`, `s_same = 3`, supporting `VCD_SELF` (mode 0), `VCD_HERE` (mode 1), `NEAR` (modes 2..5), and `SAME` (modes 6..8).
- **Resource Bounds:** Caller-supplied source slice `&[u8]`, patch slice `&[u8]`, and pre-allocated output buffer `&mut [u8]`. No dynamic heap allocation inside the core decoder.

The executable reference in `format/` uses vectors for clarity. The allocation rule applies to the decoder implementations. They all use the same reference result.

## Explicit Specification Disagreement Decisions

### 1. `COPY` Spanning Source Segment into Target Segment (RFC 3284 Section 5.3)
- **RFC 3284 text:** A `COPY` instruction's copied substring must lie **entirely within** the source segment `[0, source_len)` OR **entirely within** the target segment `[source_len, source_len + here)`.
- **Real-world disagreement:**
  - `xdelta3` (`xdelta3-decode.h`) strictly enforces this and rejects cross-boundary copies.
  - Google's `open-vcdiff` (`vcdecoder.cc`) permits a `COPY` starting in source and continuing into target.
- **`rattle-vcdiff` decision:** **Strict RFC 3284 / `xdelta3` semantics** — reject cross-boundary `COPY` with `Error::CrossSegmentCopy`. Documented and tested in `corpus/rfc3284/cross_segment_copy.json` against both references.

### 2. Overlapping Target `COPY` (Self-Referential Run Expansion)
- **RFC 3284 Section 5.3:** A `COPY` inside the target segment may start at `addr < here` with `addr + size > here`. Bytes written earlier in the same `COPY` become immediately visible to subsequent bytes of that `COPY` (byte-by-byte semantics: `ab` + copy 6 from 0 → `abababab`).
- **Proof obligation:** Every optimized variant (word-doubling, AVX2, AVX-512) must prove byte-for-byte equivalence to the recursive/byte-by-byte abstract model in `format/`.

### 3. Integer Overflow & Varint Canonical Form
- RFC 3284 Section 2 base-128 big-endian integers: decoded value must fit in `u32` (for window/section sizes) without overflow. Non-terminating varints at EOF return `Error::TruncatedVarint`; values exceeding `u32::MAX` return `Error::IntegerOverflow`.
- Leading zero groups are allowed. Check overflow when a new byte arrives. If the available groups fit and the next byte is missing, report truncation.

### 4. Window and output limits

Read each integer within its enclosing section. Check unsupported window flags before conflicting sources, then validate the segment, delta and section lengths. A window must consume every data and address byte and produce exactly its declared target length.

After checking the window layout, compare its target length to the remaining output space. Return `OutputTooSmall` if the window cannot fit. This check precedes any instruction error in that window and any error in a later window. Within an instruction, check the size against the declared target length before reading its data or address. Report a wrong final output length before unused section bytes.

### 5. Application metadata and window checksums

Version 0.2 keeps the wire version at zero. The new Linux CLI accepts both
extensions by default. The published 0.1 programs retain their original profile.
An application header is opaque, including embedded NUL bytes. Its length is a
base-128 integer and may be zero. It never selects a file, command or decoder.

An Adler-32 window contains a four-byte unsigned big-endian checksum immediately
after the three section lengths. Include it in the delta length and exclude it
from the section lengths. A short outer body is `Truncated`. Once the lengths
are available in a complete body, a partition mismatch is `InvalidWindowBounds`,
including a missing checksum byte. Then check output capacity, execute both
instructions of each code and check section consumption. Finally compare the
checksum of this window alone, including empty windows, before the next window.

Start each window at a = 1, b = 0. For every reconstructed byte x, set
a = (a + x) mod 65521 and then b = (b + a) mod 65521. Require 65536b + a
to match the stored value or return `ChecksumMismatch`. No unchecked mode is
provided. The file command must leave a previous destination untouched on a
decode error. A plan that sees only the source length cannot decide checksum
success. It must decline that window.

All serialized integer fields, including the source segment position, are
limited to 4,294,967,295. File lengths, accumulated output offsets and the sum
of a segment position and a copy address can be larger. Custom code tables and
secondary compression remain unsupported.
