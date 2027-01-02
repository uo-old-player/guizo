### Changed

- The workflow `stack` has a PostgreSQL 18.7, and the tests of `orm` and `migrate` that need a real server run against it. In CI they fail when no server is named. They passed there before without a server, and said nothing.
