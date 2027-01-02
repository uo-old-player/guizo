# Compatibility

All three Linux 0.2 decoder cores accept the same [version 0 wire format](SPEC.md). The CLI expects a complete patch file and a separate source file.

| Feature | Behavior |
|---|---|
| Magic and version | Require `D6 C3 C4 00`, header indicator zero or 4 and at least one window. A window can produce zero bytes. |
| Big-endian base-128 integers | Accept leading zero groups. Distinguish a missing final byte from overflow beyond 32 bits. |
| Windows | Support no dictionary, a source slice or a slice of earlier completed target windows. Reject conflicting flags and invalid bounds. |
| Default code table | Execute all 256 entries, including two operations in one instruction. |
| ADD, RUN and COPY | Allow overlapping target copies. Reject a single copy that crosses from dictionary to target with `CrossSegmentCopy`. |
| Address modes | Support SELF, HERE, four NEAR slots and three SAME banks of 256 entries. Reset them for each window. |
| Output capacity | Reject a window that will not fit with `OutputTooSmall` after validating its layout and before running its instructions. |
| Application header | Flag 4 in the file header introduces a length and that many opaque bytes. File names in the metadata are ignored. |
| xdelta3 checksum | Flag 4 in a window adds a four-byte big-endian Adler-32 after the section lengths. Verify the complete window before accepting the next one. A mismatch returns `ChecksumMismatch`. |
| Custom code tables and secondary compression | Return `UnsupportedFeature`. This includes DJW, FGK and LZMA. |
| Google interleaved and checksum extensions | The Google format uses version `S`, which returns `UnsupportedVersion`. |

## Large files

**The largest possible starting offset for a source segment is 4,294,967,295 bytes.** Every base-128 field has the same unsigned 32-bit limit. Multiple windows can produce more than 4 GiB of output. A 65 GiB output test does not exercise an offset above the limit. Files that require such an offset return `IntegerOverflow`.

The Linux CLI defaults to a 64 MiB output ceiling. Use the final byte count or `--max-output-bytes BYTES` on 0.2 to raise it. The limit counts output bytes. Some inputs still need both entire files and an output buffer in memory.

## Differences between reference tools

Google's decoder permits the cross-boundary copy that this profile and xdelta3 reject. The pinned xdelta3 decoder does not implement earlier target windows. Google accepts a header without windows. The [fixed cases](corpus/rfc3284/) give a separate expected result for each known difference.

All 0.1 binaries reject application headers and checksums. Linux 0.2 and the [native 0.2 previews](native/README.md) accept both. Use this command for ordinary binary inputs, with `XDELTA` unset.

```sh
xdelta3 -e -S none -s original.bin result.bin update.vcdiff
```

The pinned xdelta3 3.3.0 can enable LZMA by default. Keep secondary compression off. For archives that xdelta3 might automatically unpack, add `-D` to preserve the original bytes. Use the following command for compatibility with the released 0.1 programs.

```bash
xdelta3 -e -D -S none -A -n -s original.bin result.bin update.vcdiff
```
