### Added

- `Stdio::from` takes a `PipeReader` or a `PipeWriter`, so a program can write to the pipe that `std::io::pipe` gave.
- `std::process::Output` is `Debug`, and shows a stream that is UTF-8 as text.
