### Fixed

- `postgres::migrate` refuses a migration that ends its own transaction and one whose record the database does not keep, and ends the session when the server does not say that it released the lock.
