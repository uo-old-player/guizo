# ZIP archives

Reads and writes ZIP, the format of downloads, of office documents and of EPUB books. The compression is that of [`compress`](../compress/src/lib.rs). An archive of a stranger can't write outside of your folder, and can't fill your memory. Tested, not proved.

```rust
use zip::{Archive, Limits, Writer};

let mut writer = Writer::new();
writer.add("notes/today.txt", b"Buy milk.")?;
let bytes = writer.finish()?;

let limits = Limits { entries: 1000, each: 10 << 20, total: 50 << 20 };
let archive = Archive::open(&bytes, limits)?;
for entry in archive.entries() {
    println!("{} has {} bytes", entry.name, archive.read(entry)?.len());
}
```

[examples/zipper.rs](examples/zipper.rs) packs, lists and unpacks:

```sh
guizo/stack/build.sh guizo/stack/zip/examples/zipper.rs zipper zip
./zipper pack docs.zip README.md guizo/NOTICE
./zipper list docs.zip
./zipper unpack docs.zip new_folder
```

## What it refuses

`Archive::open` reads the list and unpacks nothing. It refuses the whole archive for one bad entry:

- **A name that leads out** of the folder: `..`, a path that starts with `/`, a drive such as `C:`, a `\\`, or a control character.
- **More than your `Limits`**: the entries, the bytes of each, and the bytes of all, as the archive declares them.
- **Two entries of one name**, or a file and a folder of one name.
- **Entries that share bytes**, the way to make a small archive unpack to a huge one.
- **An archive that says two things**: a name, a size, a checksum or a method that differs between the list and the place of the entry. Two programs would unpack two things from it.

`Archive::read` stops at the size that was declared, and refuses an entry with another size or another CRC-32. No input makes it panic.

What you still have to do: write in a new folder, as the example does. An entry with `Kind::Link` is a symbolic link, and where it leads was not looked at. Two names that differ only in capital letters are one file on Windows and on macOS, and `CON` is no file on Windows.

## What it does not do

It has no encryption, no Zip64 (for more than 4 GB or 65,534 entries), no archive in parts, and no method but stored and DEFLATE. Each is `Error::Unsupported`. Bytes in front of an archive, as in a program that unpacks itself, are refused. The whole archive is in memory.

The same calls to `Writer` give the same bytes. The time of each entry is the first of January of 1980, unless you call `set_time`.

## How it was tested

[tests/compare.py](tests/compare.py) packs with Python and unpacks here, and the other way round, on archives drawn from a seed. It also changes bytes of each archive, and asks for an error or the right files:

```sh
python3 guizo/stack/zip/tests/compare.py ./zipper 300 5
```

```text
300 archives and 1339 files, the same both ways; 1442 of 1500 broken ones refused
```

That was on 2026-12-31, with both compilers. In the other 58 the changed byte said nothing about the files, as in a comment. The tests of the crate change each byte of a small archive in seven ways, too.
