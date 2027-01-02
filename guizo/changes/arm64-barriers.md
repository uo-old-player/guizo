### Fixed

- A program for Linux on ARM64 kept the order of nearly every load and store of the baseline generator's code, by a barrier each. In two tests of `BTreeMap` that was a barrier for about a third of the instructions of x86-64, and they ran out of their 60 seconds. Now the barriers are only at atomic operations, and where a function reads whether another thread has filled its table, which had none before.
- A program for Linux on ARM64 can make every system call that `std::os::linux` has. 63 of them, such as `select`, `msgsnd`, `capset` and `getxattr`, gave `ENOSYS`, and `pipe2` and `openat2` took some flags for others.
