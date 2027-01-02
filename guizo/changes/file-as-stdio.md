### Fixed

- A `File` can be the input, the output or the error output of a program that `Command` starts, and so can an end of the pipe of another program. It takes a build with `--unproved`, as `Command` does ([issue 316](https://github.com/cfigueiroa/guizo/issues/316)).
