<p align="center">
  <img src="docs/brand/banner.jpg" width="100%" alt="rattle-framework-html: HTML for pages and emails. Every value is escaped. The picture is of Rainbowfall, a green rattlesnake by a waterfall with a rainbow.">
</p>

<h1 align="center">rattle-framework-html</h1>

<p align="center">
  <b>Build HTML in <a href="https://github.com/anthropics/rattle">Rattle</a>. Every value is escaped for you.</b>
</p>

<p align="center">
  <a href="https://github.com/jtrefry/rattle-framework-html/actions/workflows/test.yml"><img src="https://github.com/jtrefry/rattle-framework-html/actions/workflows/test.yml/badge.svg?branch=main" alt="Tests"></a>
  <img src="https://img.shields.io/badge/never_panics-proved-12a071" alt="Never panics: proved">
  <img src="https://img.shields.io/badge/status-research_preview-orange" alt="Status: research preview">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License: MIT"></a>
</p>

<p align="center">
  <a href="#the-design">The design</a> · <a href="#an-example">Example</a> · <a href="#what-is-included">What is included</a> · <a href="#how-do-i-add-this-library-to-my-app">How do I add this library to my app?</a> · <a href="https://github.com/jtrefry/rattle-framework">All libraries</a>
</p>

## The design

You build a page by calling functions such as `element` and `text`. The library writes the HTML, and escapes every piece of text and every attribute value as it goes in.

**Building an app?** Start with a framework: [rattle-framework-web](https://github.com/jtrefry/rattle-framework-web) for websites, or [rattle-framework-api](https://github.com/jtrefry/rattle-framework-api) for JSON APIs. [rattle-framework-web](https://github.com/jtrefry/rattle-framework-web) uses this library, and you can also use it on its own.

## Why it is built this way

If a visitor can put their own HTML into your page, they can run scripts as your other users. This is called cross-site scripting, and it is one of the most common security bugs on the web. It usually happens because someone forgot to escape one value.

Here there is nothing to remember, because text is always escaped. HTML has a library of its own so that other code can use it too. For example, [rattle-framework-email](https://github.com/jtrefry/rattle-framework-email) uses it for the body of an email.

## An example

This program greets two guests. The second one tries to add a script to the page.

```rust
#![dialect(Rust)]
#![never_panics]

use std::io::{stdout, Write};

use html::Html;

/// A component is a function that writes into a page.
fn guest(list: &mut Html, name: &str, site: &str) {
    list.element("li", &[], |item| {
        item.element_text("a", &[("href", site)], name);
    });
}

fn main() {
    let mut page = Html::new();
    page.doctype().element("html", &[("lang", "en")], |html| {
        html.element("head", &[], |head| {
            head.void("meta", &[("charset", "utf-8")]);
            head.element_text("title", &[], "Guests");
        });
        html.element("body", &[], |body| {
            body.element("ul", &[], |list| {
                guest(list, "Ana", "https://example.com");
                guest(list, "<script>alert(1)</script>", "javascript:alert(1)");
            });
        });
    });
    let _ = stdout().write_all(page.as_str().as_bytes());
}
```

It prints the following, all on one line. It is split up here to make it easier to read:

```html
<!DOCTYPE html>
<html lang="en">
  <head><meta charset="utf-8"><title>Guests</title></head>
  <body><ul>
    <li><a href="https://example.com">Ana</a></li>
    <li><a href="about:invalid">&lt;script&gt;alert(1)&lt;/script&gt;</a></li>
  </ul></body>
</html>
```

The script became harmless text, and the unsafe link became `about:invalid`. CI builds this program on every change, and the compiler proves that it cannot panic.

## What is included

| Name | What it does |
|---|---|
| `element`, `element_text` | Adds an element that contains other elements, or one that contains only text. The closing tag is added for you |
| `void` | Adds an element that has no content, such as `<br>` |
| `text`, `number` | Adds text or a number |
| `append` | Adds a piece of HTML that you built earlier |
| `doctype` | Adds the first line of a page |
| `Html::trusted` | Adds HTML **without escaping it**. Use it only for HTML that you wrote yourself, such as an icon |
| `as_str`, `into_string`, `len`, `is_empty` | Reads the result |
| `escape_text`, `escape_attribute` | Escapes one value, without building HTML |

## What it protects you from

- **Injected HTML.** The characters `<`, `>`, `&` and both kinds of quotes are escaped in text and in attributes.
- **Injected element and attribute names.** These must be written in your source code. They cannot come from a request.
- **Unsafe links.** Only `http`, `https`, `mailto` and links within your site are allowed. Anything else, such as `javascript:`, becomes `about:invalid`.
- **Scripts in attributes.** `onclick` and similar attributes are left out, and so is `srcdoc`.

**It cannot protect the inside of `script` and `style` elements.** Browsers do not treat what is in those as normal text, so escaping does not help. Never put anything from a request in them.

## How do I add this library to my app?

If you created your app with [rattle-framework](https://github.com/jtrefry/rattle-framework/blob/main/docs/start.md), you can add this library with the same script that created the app. Run this command in the app's folder:

```sh
python3 libs/rattle-framework/scripts/app.py add html
```

The script also adds any other libraries that this one needs.

If you set up your app by hand, clone this library and tell Bazel to use that folder. The module name is `rattle_framework_html`. Add the following to `MODULE.bazel`, and add `@rattle_framework_html//:html` to the `deps` in `BUILD.bazel`:

```
bazel_dep(name = "rattle_framework_html")
local_path_override(
    module_name = "rattle_framework_html",
    path = "../rattle-framework-html",
)
```

[Start an app](https://github.com/jtrefry/rattle-framework/blob/main/docs/start.md) has the shared instructions for adding a library by cloning it, and for using the unofficial community registry.

## See it in a real game

[![A hiker on a forest path at a coiled golden rattlesnake, with a red ring that shows how far it can bite.](https://raw.githubusercontent.com/jtrefry/rattle-trail/main/docs/images/trail.jpg)](https://rattletrail.com)

**[Play Rattle Trail now](https://rattletrail.com)**, free in your browser. It is a multiplayer 3D game, and the showcase for the whole family. Its pages are built with this `Html` type. The [game's code](https://github.com/jtrefry/rattle-trail) is open too.

## Before you use it in production

- **Rattle is a research preview.** Anthropic says that it has not been security audited and should not be used in production. The same is true of this library.
- **Know what the proof covers.** The compiler proves that this library is memory safe and can never panic. It also proves that escaping works: what `text`, `escape_text` and `escape_attribute` write is your text with `&`, `<`, `>` and both kinds of quotes replaced, and nothing else changed. For everything else, we use tests to check that the library does the right thing. [Rattle's threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md) explains what the proofs assume.
- **Running out of memory** still stops the program.

## More

This is one of the small libraries that make up [rattle-framework](https://github.com/jtrefry/rattle-framework). Its documentation explains [the goals](https://github.com/jtrefry/rattle-framework/blob/main/docs/goals.md), [how the libraries fit together](https://github.com/jtrefry/rattle-framework/blob/main/docs/dependencies.md), and [every feature you can use today](https://github.com/jtrefry/rattle-framework/blob/main/docs/features.md).

To work on this library, start with [AGENTS.md](AGENTS.md). Run the tests with `bazel test //...` on x86-64 Linux.

The snake at the top is Rainbowfall. It was drawn with the tools of [Rattle Trail](https://github.com/jtrefry/rattle-trail), and is not in the game yet.

MIT License. See [LICENSE](LICENSE). An independent project, not affiliated with Anthropic.
