# PORTING.md — Implementation & Proof Roadmap

Follow strictly in dependency order. Do not start Phase N+1 until Phase N passes both its AnTT proof build AND `oracle/run_diff.py`.

| Phase | Crate | Deliverable | Proof Obligation |
|---|---|---|---|
| 1 | `integers/` | Bounded base-128 big-endian varint reader | Exact value, consumed bytes, EOF/overflow errors, `#![total]` |
| 2 | `format/` | Header + window framing + compact RFC 3284 reference decoder (`twin`) | Cleanly mirrors into AnTT; passes 100% of `oracle/run_diff.py` |
| 3 | `instructions/` | `ADD` and `RUN` execution | Produced bytes match abstract interpreter; bounded writes |
| 4 | `instructions/` | `COPY` with direct addresses (source & overlapping target) | Byte-by-byte equivalence for overlapping target copies; rejects source→target cross-boundary |
| 5 | `addresses/` | Address cache (`SELF`, `HERE`, `NEAR[4]`, `SAME[768]`) | Exact cache state transitions and decoded addresses |
| 6 | `instructions/` | Full 256-entry default code table (single & paired ops) | All 256 entries match RFC 3284 Table 5.6 |
| 7 | `decoder/` | Complete scalar decoder for v0 profile | Full top-level theorem in `PROOF_SCOPE.md` |
| 8 | `decoder/` | Optimized decoder (word-doubling / AVX2 / AVX-512 where profiled) | Proves the **exact same** top-level theorem as Phase 7 |

## Checkpoints for Differential Debugging
1. `header` — magic, version, header indicator
2. `window_meta` — source/target segment bounds, section offsets & lengths
3. `inst_stream` — decoded sequence of `(ADD | RUN | COPY, size, mode)`
4. `addr_cache` — resolved address + post-update `near`/`same` slots
5. `output` — reconstructed target bytes or documented `Error` variant
