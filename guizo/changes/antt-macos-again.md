### Fixed

- On macOS the proved kernel ends the process again where the system gives it no fresh pages, and the tests of `antt-core` run without `timeout`. Both had gone when the core of Open Rattle was taken in.
- The hosted check that takes each macOS correction out works on the code as it is now, and Miri leaves out the test that reads `/proc`.
