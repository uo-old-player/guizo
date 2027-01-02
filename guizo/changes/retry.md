### Added

- `retry`: tries again after waits that double and are drawn at random, with one limit of time for all tries. It also limits the calls in a time, for all or for each key, and has a pool of connections that never opens more than you allow ([page](https://github.com/guizo-project/guizo/blob/main/guizo/stack/retry/README.md)).
