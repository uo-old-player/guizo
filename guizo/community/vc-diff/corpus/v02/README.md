# Application headers and xdelta3 window checksums

Run these checks from the repository root.

```sh
python3 -B oracle/run_diff.py --selftest --profile v02 --require-live \
  --xdelta3 build/references/xdelta3 --open-vcdiff build/references/vcdiff
python3 -B scripts/check-extensions.py
```

Add `--candidate PATH` to both commands to test a v0.2 CLI. The second
command also checks capacity, error order, and preservation of an existing
output on failure, including hard links to either input.

The default oracle profile remains `v01`. Selecting `v02` checks both
manifests and runs the original corpus plus this directory. Two original
patches now succeed. Both `app_header` and `adler32` add a single byte,
`a`. Their v0.1 expectations remain in the original files.

## Reference behavior

The pinned [xdelta3 decoder](https://github.com/jmacd/xdelta/blob/3422850e9f60639e9bc4c70d081430967550ad1d/xdelta3/xdelta3-decode.h#L985-L1025)
counts four checksum bytes in the delta after the section lengths.
It [starts Adler-32 at one for each target window](https://github.com/jmacd/xdelta/blob/3422850e9f60639e9bc4c70d081430967550ad1d/xdelta3/xdelta3-decode.h#L697-L707).
The Python oracle uses `zlib.adler32` on the completed window. The recorded
`xdelta3_extensions` patch came from `xdelta3 -e -S none -s old new delta`
with the fixture source and expected target saved as `old` and `new`.
The two adjacent corruption cases each flip one bit of that patch.

The pinned [Google decoder](https://github.com/google/open-vcdiff/blob/868f459a8d815125c2457f8c74b12493853100f9/src/vcdecoder.cc#L367-L376)
enables its own checksum format only for version S. It can interpret
application metadata as window bytes and reject a checked window on its
length alone. It accepts the reserved-header example as empty output.
xdelta3 rejects the prior-target example because it lacks VCD_TARGET
support. The fixture fields `xdelta3` and `open_vcdiff` record the observed
bytes or rejection diagnostic for each difference. Neither tool takes
the Rattle output capacity argument.
