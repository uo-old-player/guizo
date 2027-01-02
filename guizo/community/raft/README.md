# rattle-raft

Pure-Rattle **Sans-I/O Ongaro-Ousterhout Raft consensus state machine** for the [Rattle](https://github.com/anthropics/rattle) programming language (`x86_64-linux`).

## Features

- **Deterministic Sans-I/O Consensus (`RaftNode`)** — Decouples Raft consensus rules (`Follower`, `Candidate`, `Leader`) from networking, timers, and disk I/O via explicit `tick()`, `step(RaftMessage)`, `propose(Vec<u8>)`, and `drain_outputs() -> Vec<RaftOutput>`.
- **Full Raft Safety Guarantees** — Implements §5.2 Leader Election, §5.4.1 Up-to-Date Log Vote Restriction, §5.3 `AppendEntries` Conflict Backtracking (preserving matching prefixes on out-of-order RPCs), and §5.4.2 Current-Term Majority Commit Rule.
- **Log Compaction & Snapshot Transfer (`compact_to_snapshot`, `InstallSnapshot`)** — Automatically streams compacted state snapshots to lagging followers whose `next_index` falls behind the compacted log prefix.

## Bazel Usage

```python
bazel_dep(name = "rattle_raft", version = "0.1.0")
git_override(
    module_name = "rattle_raft",
    remote = "https://github.com/PraxisGrove/rattle-raft.git",
    commit = "<COMMIT_SHA>",
)
```

## License

Apache-2.0
