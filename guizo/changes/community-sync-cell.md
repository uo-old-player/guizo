### Fixed

- `community/sync`: the test that two writers of `AtomicSeqCell` do not meet no longer rests on a wait of 200 ms, and the page says that this cell is not lock-free.
