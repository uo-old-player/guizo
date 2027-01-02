### Fixed

- On Windows, the program that runs the tests of the standard library stopped at the first test with an empty variable. 442 tests had no result in [run 52983523863](https://github.com/guizo-project/guizo/actions/runs/52983523863) for that.
- The test of the message box presses the button until the program ends.
- That program also stopped at a test that leaves other programs running, because those hold the output of the test open. 20 tests had no result in [run 53001688311](https://github.com/guizo-project/guizo/actions/runs/53001688311) for that. It now ends them first.
