# rattle-sql

Injection-proof parameterized SQL query builder, multi-dialect placeholder renderer (**PostgreSQL `$1`**, **SQLite `?1`**, **MySQL `?`**), and checksum-verified schema migration planner written in pure Rattle (`x86_64-linux`, Bazel `9.3.1`).

## Features

- **Identifier Escaping (`quote_ident`)**: Prevents identifier injection across schema-qualified table and column names.
- **`SelectQuery`, `InsertQuery`, `UpdateQuery`, `DeleteQuery`**: Fluent builders supporting `JOIN`, `WHERE` (`=`, `!=`, `<`, `<=`, `>`, `>=`, `IN`, `IS NULL`), `ORDER BY`, `LIMIT/OFFSET`, multi-row bulk `INSERT`, `ON CONFLICT DO NOTHING / DO UPDATE`, `RETURNING`, and unfiltered `UPDATE`/`DELETE` safety guards.
- **`MigrationPlan`**: Validates monotonic migration versions and FNV-1a 64-bit SQL content checksums against applied history.
