# Decisions — rattle-vcdiff

| # | Decision | Reason |
|---|---|---|
| D1 | Pin `anthropics/rattle` release commit `3237c149` instead of tracking `openrattleorg/rattle` `main`. | Reproducible proof checking; Open Rattle fixes can be evaluated on a separate branch. |
| D2 | Split the work across `format`, `integers`, `addresses`, `instructions`, `wide`, `bulk`, `decoder` and `cli`. | Rattle rechecks whole crates. A change to a block proof can leave the reference and scalar operations alone. |
| D3 | Strict RFC 3284 / `xdelta3` rejection of source→target cross-segment `COPY`. | Matches written RFC 3284 Section 5.3; explicitly documented against `open-vcdiff` divergence. |
| D4 | Zero-heap caller-provided output buffer `&mut [u8]` in v0 core decoder. | Eliminates heap OOM failure mode from the trusted base and makes bounds proofs direct. |
| D5 | Independent Python RFC 3284 oracle + `xdelta3`/`open-vcdiff` runner built before Rattle code. | Prevents the Rattle parser "specification gap" (proving a flawed spec). |
| D6 | Check window capacity after partitioning the delta and before executing any operation. | A malformed layout has its own error. A later instruction failure cannot override an earlier shortage of space. |
| D7 | Share the window and instruction loops. Vary only the target copy method. | All three entry points prove the same contract. The scalar path also handles short tails. |
| D8 | Select the AVX-512 processor at build time. | A verified machine-code routine can require a specific CPU. A separate target avoids running it on a default machine. |
| D9 | Default the file tool to 64 MiB of output and accept a byte limit. | Bound expansion by default while letting callers with a known size decode in one pass up to 64 MiB. The library always uses the supplied slice. |
| D10 | Keep `MODULE.bazel.lock` with the project. | Record the resolved Bazel dependencies, including the platform rules used to select the AVX-512 build. The separate `UPSTREAM.lock` pins Rattle and the external decoders. |
| D11 | Prove the planned output against the same bounded reference for any source of a given length. | The patch determines every source range. A partial update can skip most of the file. A separate safety clause covers ranges that total list operations could silently shorten. |
| D12 | Keep planning, optional caches and file writes outside the allocation-free core. | Limit the plan by instruction bytes and window count. Large inserts stay borrowed. Dense operations can go straight to the memory decoder. |
| D13 | Use portable block doubling for long scalar copies and recognize literal runs. | An overlapping copy may need its own newly written bytes. The proofs preserve that order and the untouched tail without extra padding. |
| D14 | Prepare bounded output space during large fallback reads, and use up to two helpers for large file transfers. | Time spent waiting on Linux page allocation dominated the Make update. Thread refusal falls back to serial work. CPU and elapsed time need separate measurements. |
| D15 | Store only marked stripes for sparse backward references. | A small backward reference should not require touching every page in the window. Compaction preserves the entire seed of an overlapping copy. |
| D16 | Add optional application headers and mandatory verification of any xdelta3 Adler-32 in the 0.2 Linux profile. | Metadata never controls a path. A window checksum covers reconstructed bytes, so the length-only planner must decline it. Keep the 0.1 corpus and oracle profile for the native previews. |
| D17 | Use exclusive creation to decode independent windows once on new paths. | An error in a later window may finish first. Join workers and retry in order to identify the first error. Validate existing destinations before truncation. |
| D18 | Read large independent patches one window at a time. | A bounded lookahead finds the section lengths. A legal longer header takes the ordinary route. Group small reads or reuse a bounded dictionary cache according to operation density. |
| D19 | Keep every wire integer at 32 bits. | Raising just the source offset limit would invalidate arithmetic bounds in the proof, planner and native translation. Document this separately from aggregate file size. |
| D20 | Read ahead on the new portion of large, sliding dictionaries. | Short, scattered requests were expensive when files started on disk. Keep the read hints separate from the checked reads, and skip hints for tiny outputs or oversized ranges. |
| D21 | Reuse blocks of an exclusively created output as target history on ordinary pages. | Avoid faulting in a whole window up front. Only the flushed prefix is readable. Use full windows for existing destinations and checksum verification. |
| D22 | Give large planned updates one ordered writer on two or three available CPUs. | Alternating buffers let the next window decode during a write. A single writer owns the destination cursor, including direct file transfers. |
| D23 | Stop materializing a window at the last long target repetition only when the suffix is independent of earlier output. | A few trailing edits should not require a second large buffer. A later target copy still requires the original history. |
