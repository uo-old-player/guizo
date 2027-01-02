### Added

- `guizo/community` has the libraries of 55 projects of other people, with their licences and their names: JSON, YAML, Protocol Buffers, gRPC, Markdown, HTML, SQL, regular expressions, LZ4, DNS, SAT solvers with checked answers, and more. Their own tests pass with the compiler of Guizo, and some have a correction here. No proof of theirs was checked again.
- `guizo/ci/projects.py` compiles a whole project from its `BUILD.bazel` files and runs its tests, without Bazel. With `--box` both happen in a container with no network. A `BUILD.bazel` file is parsed by `guizo/ci/build_files.py`, and never run.
