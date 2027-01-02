### Added

- A library that gives a program its files, clock, environment and output as one value, `world`. The one for tests is in memory: it can fail at the call that you name, cut a write in the middle, and lose what was not synced when the power goes. `every_failure` and `every_crash` repeat a test with each call failing in its turn, and name the one that broke it ([page](https://github.com/guizo-project/guizo/blob/main/guizo/stack/world/README.md)).
