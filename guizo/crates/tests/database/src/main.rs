// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `rusqlite` as a program uses it. For Guizo, `from-cargo` puts a stand-in in its place.

use std::error::Error as _;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rusqlite::types::{Value, ValueRef};
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension, TransactionBehavior, params, params_from_iter};

struct Book {
    id: i64,
    title: String,
    pages: Option<i64>,
    price: f64,
}

fn book(row: &rusqlite::Row<'_>) -> rusqlite::Result<Book> {
    Ok(Book { id: row.get(0)?, title: row.get("title")?, pages: row.get(2)?, price: row.get::<_, f64>("PRICE")? })
}

fn show<T: std::fmt::Debug>(what: &str, done: rusqlite::Result<T>) {
    match done {
        Ok(value) => println!("{what}: {value:?}"),
        Err(why) => println!("{what}: {why} | {:?}", why.source().map(|s| s.to_string())),
    }
}

fn shelf(db: &Connection, params: impl rusqlite::Params) -> rusqlite::Result<Vec<String>> {
    let mut statement = db.prepare("SELECT title FROM book WHERE pages > ?1 ORDER BY id")?;
    let titles = statement.query_map(params, |row| row.get(0))?;
    titles.collect()
}

fn list(db: &Connection) -> rusqlite::Result<()> {
    let mut statement = db.prepare("SELECT id, title, pages, price FROM book ORDER BY id")?;
    let names: Vec<&str> = statement.column_names().collect();
    println!("{names:?} {}", statement.column_count());
    for one in statement.query_map([], book)? {
        let one = one?;
        println!("  {} {} {:?} {}", one.id, one.title, one.pages, one.price);
    }
    Ok(())
}

fn main() -> rusqlite::Result<()> {
    let mut db = Connection::open_in_memory()?;
    db.busy_timeout(Duration::from_secs(2))?;
    db.execute_batch(
        "CREATE TABLE book (id INTEGER PRIMARY KEY, title TEXT NOT NULL UNIQUE, pages INTEGER, price REAL);
         CREATE TABLE raw (a, b);",
    )?;
    let title = "Dune";
    let pages = 412u32;
    let insert = "INSERT INTO book (title, pages, price) VALUES (?1, ?2, ?3)";
    println!("{}", db.execute(insert, params![title, pages, 9.5])?);
    println!("{}", db.execute(insert, (String::from("Emma"), None::<i64>, 7))?);
    println!("{}", db.execute(insert, [&"Ulysses", &"730", &"1"])?);
    println!("rowid {} changes {}", db.last_insert_rowid(), db.changes());
    list(&db)?;
    println!("{:?}", shelf(&db, [100])?);
    println!("{:?}", shelf(&db, params![500i64])?);

    let count: i64 = db.query_row("SELECT count(*) FROM book", [], |row| row.get(0))?;
    println!("count {count}");
    let by_id = "SELECT title FROM book WHERE id = ?1";
    show("none", db.query_row(by_id, [99], |row| row.get::<_, String>(0)));
    show("optional", db.query_row(by_id, [99], |row| row.get::<_, String>(0)).optional());
    show("found", db.query_row(by_id, (1,), |row| row.get::<_, String>(0)).optional());
    show("type", db.query_row("SELECT title FROM book", (), |row| row.get::<_, i64>(0)));
    show("null", db.query_row("SELECT NULL AS nothing", (), |row| row.get::<_, String>("nothing")));
    show("range", db.query_row("SELECT 1000", (), |row| row.get::<_, u8>(0)));
    show("index", db.query_row("SELECT 1", (), |row| row.get::<_, i64>(3)));
    show("name", db.query_row("SELECT 1 AS a", (), |row| row.get::<_, i64>("b")));
    show("utf8", db.query_row("SELECT CAST(x'ff41' AS TEXT)", (), |row| row.get::<_, String>(0)));
    show("syntax", db.execute("SELEC 1", ()));
    show("syntax with space", db.prepare("  SELECT * FROM nowhere  ").map(|_| ()));
    show("two", db.prepare("SELECT 1; SELECT 2").map(|_| ()));
    show("rows from execute", db.execute("SELECT 1", ()));
    show("few", db.execute("INSERT INTO raw VALUES (?1, ?2)", (1,)));
    show("many", db.execute("INSERT INTO raw VALUES (?1, ?2)", params![1, 2, 3, 4]));
    show("few in a list", db.execute("INSERT INTO raw VALUES (?1, ?2)", params![1]));
    let twice = db.execute("INSERT INTO book (title) VALUES (?1)", ["Dune"]);
    if let Err(rusqlite::Error::SqliteFailure(error, _)) = &twice {
        println!("{} {} {:?}", error.code == ErrorCode::ConstraintViolation, error.extended_code, error);
    }
    show("twice", twice);

    let mut values = vec![Value::Integer(5), Value::Text("five".to_string())];
    values.push(Value::Null);
    values.push(Value::Real(0.5));
    values.push(Value::Blob(vec![0, 1, 255]));
    db.execute("INSERT INTO raw VALUES (?1, ?2)", params_from_iter(values.iter().take(2)))?;
    for value in &values {
        let back: Value = db.query_row("SELECT ?1", params_from_iter([value]), |row| row.get(0))?;
        let kind = db.query_row("SELECT ?1", [value], |row| Ok(row.get_ref(0)?.data_type()))?;
        println!("{back:?} {kind} {}", back == *value);
    }
    let text = db.query_row("SELECT b FROM raw", [], |row| Ok(matches!(row.get_ref(0)?, ValueRef::Text(b"five"))))?;
    println!("text {text}");
    let blob: Vec<u8> = db.query_row("SELECT ?1", params![[7u8, 8, 9]], |row| row.get(0))?;
    println!("{blob:?}");

    let limit = 3i64;
    let word = String::from("x");
    let mixed: &[&dyn rusqlite::ToSql] = &[&limit, &word];
    let joined: String = db.query_row("SELECT ?1 || ?2", mixed, |row| row.get(0))?;
    println!("{joined}");

    {
        let mut statement = db.prepare("SELECT abs(column1) FROM (VALUES (-1), (-2), (-9223372036854775808), (4))")?;
        let mut rows = statement.query([])?;
        loop {
            match rows.next() {
                Ok(Some(row)) => println!("row {}", row.get::<_, i64>(0)?),
                Ok(None) => break,
                Err(why) => {
                    println!("stopped: {why}");
                    break;
                }
            }
        }
    }
    {
        let mut find = db.prepare_cached("SELECT 1 FROM book WHERE title = ?")?;
        println!("{} {}", find.exists(["Emma"])?, find.exists(["Iliad"])?);
        let mut add = db.prepare("INSERT INTO book (title, pages) VALUES (?, ?)")?;
        println!("{}", add.insert(("Iliad", 704))?);
        println!("{} {}", add.execute(("Odyssey", 541))?, find.exists(["Iliad"])?);
    }

    let tx = db.transaction()?;
    tx.execute("DELETE FROM book", [])?;
    println!("inside {}", shelf(&tx, [0])?.len());
    drop(tx);
    println!("after a drop {}", shelf(&db, [0])?.len());
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    println!("deleted {}", tx.execute("DELETE FROM book WHERE pages IS NULL", [])?);
    tx.commit()?;
    let tx = db.transaction()?;
    tx.execute_batch("DELETE FROM book")?;
    tx.rollback()?;
    list(&db)?;

    let dir = std::env::temp_dir().join(format!("guizo-database-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("a.db");
    {
        let db = Connection::open(&file)?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "user_version", 7)?;
        println!("version {}", db.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))?);
        db.execute_batch("CREATE TABLE t (x); INSERT INTO t VALUES (1), (2);")?;
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let shared = Arc::new(Mutex::new(Connection::open_with_flags(&file, flags)?));
    let other = Arc::clone(&shared);
    std::thread::spawn(move || {
        let db = other.lock().unwrap();
        show("read only", db.execute("INSERT INTO t VALUES (3)", []));
        show("sum", db.query_row("SELECT sum(x) FROM t", [], |row| row.get::<_, i64>(0)));
    })
    .join()
    .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    show("open", Connection::open("/nowhere/at/all.db").map(|_| ()));
    Ok(())
}
