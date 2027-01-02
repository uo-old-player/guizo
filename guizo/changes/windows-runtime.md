### Added

- The crate `windows` (`rattle/library/unproved/windows`), for programs built with `--target x86_64-windows`: it loads any DLL, calls its functions, and opens, paints and closes windows. By Qubitpage, in [commit 7ba930c0](https://github.com/lambda-world-zen/rattle-zen/commit/7ba930c0da791bd5e48c6f04a87bb947c404acfa) of their fork. Here it calls `LoadLibraryExW` and `GetProcAddress`, and not that fork's own runtime, which would be a second one beside ours. It looks for a bare name in the system's folder only, and loses no message of a window. It is tested under Wine, and not proved.
- `std::process::Command` starts programs on Windows. By AlxcBTW, in [commit 0ff86ee5](https://github.com/rattle-foundation/rattle/commit/0ff86ee57a0356df5b62bdf80d260de2284882de) of the Rattle Foundation's repository.

### Fixed

- No program could be built for Windows. The library did not compile for it, since `Command` had come in without its files for Windows.
