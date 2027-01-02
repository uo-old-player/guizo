### Changed

- `cargo guizo proof-status` says `declared proved`, and that it checked nothing: it reads a field of `rattle.toml`. In `--json` the field `proved` is now `declared_proved`, and `checked_here` is false.
