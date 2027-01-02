### Fixed

- A test that called `exit(50)` passed, since the runner reads that status as a test that returned. It fails now. By Rishi Jindal.
