### Added

- `runtime::simulate`: `every_order` runs the tasks of a test in every order that they can take, and gives the first one that breaks its promise, for `replay` to run again. `simulate` takes the order from a seed. The time is simulated, so a `sleep` of a day ends at once, and tasks that wait for each other are found and do not hang ([page](https://github.com/guizo-project/guizo/blob/main/guizo/stack/runtime/README.md#tests-in-every-order)).
