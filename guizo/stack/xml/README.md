# XML, read and written

Reads XML 1.0 with namespaces into a tree, or piece by piece, and writes it. Invoices, feeds, maps and the parts of an office document are XML. It has no DTD, so a document of a stranger can't grow by its entities, open a file or call an address. Tested, not proved.

```rust
use xml::{parse, write, Element, Limits, Name};

let order = parse(b"<order><item n='2'>Milk &amp; bread</item></order>", Limits::default())?;
let item = order.child("item").ok_or("no item")?;
assert_eq!((item.attribute("n"), item.text().as_str()), (Some("2"), "Milk & bread"));

let text = write(&Element::new(Name::new("paid")).with("by", "card").saying("7 < 8"))?;
assert!(text.ends_with("<paid by=\"card\">7 &lt; 8</paid>\n"));
```

[examples/rewrite.rs](examples/rewrite.rs) reads files and writes each again, and says where one is broken:

```sh
guizo/stack/build.sh guizo/stack/xml/examples/rewrite.rs rewrite xml
printf '<a>\n  <b>\n</a>' > broken.xml
./rewrite broken.xml
```

```text
broken.xml: line 3, column 4: an end that is not of the last element
```

## What it promises

- **`<!DOCTYPE` is refused**, with an error of its own. So is every entity but the five of XML: `&lt;`, `&gt;`, `&amp;`, `&quot;` and `&apos;`. HTML that uses `&nbsp;` is no XML.
- **`Limits`** has how deep a document may go, 100 levels unless you say more, and how many parts it may have. No limit goes beyond 1,000 levels. A tree can take fifty times the bytes of its document, so set `parts` for what you expect.
- **Namespaces are read.** A name has its address in `space`, and the prefix that the document used. Compare `space` and `local`, because another document may use another prefix for the same thing. `child` and `attribute` look at the name alone.
- **What `write` gives reads back as the same tree**, with `\r`, tabs and line ends in attributes too. What XML has no way to say is an error: a `\0`, a name with a space, one attribute twice.
- **Every error has a line and a column**, and no input makes it panic.

It reads UTF-8, US-ASCII and ISO-8859-1, as the first line of the document says, and refuses UTF-16 and the others by name. Comments and instructions are checked and left out. There is no check against a schema, no XPath and no signature: the bytes of an invoice that was signed have to stay as they came, so do not write it again.

`Reader` gives the pieces of a document in order, for one that is too large for a tree. Its text still has to be in memory.

## How it was tested

[tests/compare.py](tests/compare.py) draws documents from a seed, breaks more than half of them, and asks the parser of Python (expat) too. Both have to refuse the same ones, and what `write` gives has to be the same tree for Python:

```sh
python3 guizo/stack/xml/tests/compare.py ./rewrite 40000 9
```

```text
39511 documents, 20011 of them good, 0 differences
```

That was on 2026-12-31, with both compilers. Python also takes a version that XML does not have, such as `1.0-`, and `UTF---8` for an encoding. Those documents are refused here, and the script passes over them. An earlier run found one that Python refused and this library took, an instruction with a colon in its name: it is refused now.
