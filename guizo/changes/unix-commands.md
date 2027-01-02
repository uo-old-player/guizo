### Added

- `std::os::unix::process::CommandExt` has `arg0`, `process_group`, `uid`, `gid` and `exec`, in a build with `--unproved`. `exec` gives the new program the streams, the folder and the variables of the `Command`. There is no `pre_exec` yet.
