//! The last pass: the trees become HTML, as goldmark writes it and bluemonday's policy for user content lets it
//! through.

use crate::block::Document;
use crate::block::Kind as BlockKind;
use crate::inline::Inlines;
use crate::inline::Kind;
use crate::inline::Node;
use crate::util::NONE;
use crate::util::Seg;
use crate::util::is_punct;
use crate::util::push_rune;
use crate::util::sub;
use crate::writer::Address;
use crate::writer::Element;
use crate::writer::Fixed;
use crate::writer::Plain;
use crate::writer::Tag;
use crate::writer::Writer;

/// Takes the backslash escapes and the character references out of `text`.
pub fn resolve(text: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while let Some(&c) = text.get(i) {
        if c == b'\\' {
            if let Some(&next) = text.get(i + 1) {
                if is_punct(next) {
                    out.push(next);
                    i += 2;
                    continue;
                }
            }
        }
        if c == b'&' {
            if let Some((cp, end)) = crate::url::numeric_reference(text, i, true) {
                push_rune(&mut out, cp);
                i = end;
                continue;
            }
            if let Some((chars, end)) = crate::url::named_reference(text, i) {
                out.extend_from_slice(chars.as_bytes());
                i = end;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Whether bluemonday lets `text` be a `title` or an `alt`: letters, numbers, white space and a few marks.
fn is_plain(text: &[u8]) -> bool {
    let mut i = 0usize;
    while let Some(&c) = text.get(i) {
        if c < 0x80 {
            let ok = c.is_ascii_alphanumeric()
                || matches!(c, b' ' | b'\t' | b'\n' | 0x0c | b'\r')
                || matches!(c, b'-' | b'_' | b'\'' | b',' | b'[' | b']' | b'!' | b'.' | b'/' | b'\\' | b'(' | b')');
            if !ok {
                return false;
            }
            i += 1;
            continue;
        }
        let (cp, len) = crate::util::decode(text, i);
        if !crate::unicode::is_letter_or_number(cp) {
            return false;
        }
        i += len;
    }
    true
}

/// Whether bluemonday lets `text` be a `class`: letters, numbers, white space, `_` and `-`, and not empty.
fn is_class(text: &[u8]) -> bool {
    let mut i = 0usize;
    while let Some(&c) = text.get(i) {
        if c < 0x80 {
            let ok = c.is_ascii_alphanumeric() || matches!(c, b' ' | b'\t' | b'\n' | 0x0c | b'\r' | b'_' | b'-');
            if !ok {
                return false;
            }
            i += 1;
            continue;
        }
        let (cp, len) = crate::util::decode(text, i);
        if !crate::unicode::is_letter_or_number(cp) {
            return false;
        }
        i += len;
    }
    !text.is_empty()
}

/// Whether `list`, which is sorted, has `key`.
fn has(list: &[usize], key: usize) -> bool {
    let mut lo = 0usize;
    let mut hi = list.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let at = match list.get(mid) {
            Some(&at) => at,
            None => return false,
        };
        if at == key {
            return true;
        }
        if at < key {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    false
}

pub struct Renderer<'a> {
    doc: &'a Document<'a>,
    inlines: &'a Inlines,
    /// The root of each block's inlines, by the block's number.
    roots: &'a [usize],
    out: Writer,
    /// Whether each link that is open got its `<a>`.
    links: Vec<bool>,
    /// Whether a table cell is being written, where a code span leaves out the backslash before a `|`.
    in_cell: bool,
}

impl<'a> Renderer<'a> {
    pub fn new(doc: &'a Document<'a>, inlines: &'a Inlines, roots: &'a [usize]) -> Renderer<'a> {
        Renderer { doc, inlines, roots, out: Writer::new(), links: Vec::new(), in_cell: false }
    }

    /// Writes the document, and gives the writer that has it.
    pub fn run(mut self) -> Writer {
        let doc = self.doc;
        let tree = &doc.tree;
        let mut n = tree.first(0);
        // Each block is entered once and left once, so neither count reaches the number of blocks.
        let mut enters = tree.len();
        let mut leaves = tree.len();
        while n != NONE && enters > 0 {
            enters -= 1;
            self.enter_block(n);
            let child = tree.first(n);
            if child != NONE {
                n = child;
                continue;
            }
            loop {
                if leaves == 0 {
                    return self.out;
                }
                leaves -= 1;
                self.leave_block(n);
                let next = tree.next(n);
                if next != NONE {
                    n = next;
                    break;
                }
                n = tree.parent(n);
                if n == 0 || n == NONE {
                    return self.out;
                }
            }
        }
        self.out
    }

    fn heading_tag(&mut self, n: usize, open: bool) {
        let level = self.doc.blocks.get(n).map(|block| block.level).unwrap_or(1);
        self.out.fixed(crate::writer::heading(level, open));
    }

    fn enter_block(&mut self, n: usize) {
        let doc = self.doc;
        let tree = &doc.tree;
        match self.doc.kind(n) {
            BlockKind::Paragraph => {
                self.out.fixed(Fixed::Paragraph);
                self.inline_content(n);
            }
            BlockKind::TextBlock => self.inline_content(n),
            BlockKind::Heading => {
                self.heading_tag(n, true);
                self.inline_content(n);
            }
            BlockKind::Blockquote => self.out.fixed(Fixed::Quote),
            BlockKind::List => {
                let ordered = self.doc.blocks.get(n).map(|block| block.ordered).unwrap_or(false);
                // bluemonday takes an ordered list's `start` off.
                self.out.fixed(if ordered { Fixed::Ordered } else { Fixed::Bullets });
            }
            BlockKind::ListItem => {
                self.out.fixed(Fixed::Item);
                let first = tree.first(n);
                if first != NONE && self.doc.kind(first) != BlockKind::TextBlock {
                    self.out.fixed(Fixed::Newline);
                }
            }
            BlockKind::CodeBlock => {
                self.out.fixed(Fixed::PreCode);
                self.code_lines(n);
            }
            BlockKind::FencedCode => {
                match self.language(n) {
                    Some(class) => {
                        self.out.fixed(Fixed::Pre);
                        let mut tag = Tag::new(Element::Code);
                        tag.plain(Plain::Class, &class);
                        self.out.tag(tag);
                    }
                    None => self.out.fixed(Fixed::PreCode),
                }
                self.code_lines(n);
            }
            // goldmark writes a comment in place of raw HTML, and bluemonday leaves the line's end.
            BlockKind::HtmlBlock => self.out.fixed(Fixed::Newline),
            BlockKind::ThematicBreak => self.out.fixed(Fixed::Rule),
            BlockKind::Table => self.out.fixed(Fixed::Table),
            BlockKind::TableHeader => self.out.fixed(Fixed::Head),
            BlockKind::TableRow => self.out.fixed(Fixed::Row),
            BlockKind::TableCell => {
                // A column's alignment is a `style`, which bluemonday takes off.
                let header = self.doc.kind(tree.parent(n)) == BlockKind::TableHeader;
                self.out.fixed(if header { Fixed::HeadCell } else { Fixed::Cell });
                self.inline_content(n);
            }
            BlockKind::Document | BlockKind::LinkRef => {}
        }
    }

    fn leave_block(&mut self, n: usize) {
        let doc = self.doc;
        let tree = &doc.tree;
        match self.doc.kind(n) {
            BlockKind::Paragraph => self.out.fixed(Fixed::ParagraphEnd),
            BlockKind::TextBlock => {
                let root = self.roots.get(n).copied().unwrap_or(NONE);
                if tree.next(n) != NONE && self.inlines.tree.first(root) != NONE {
                    self.out.fixed(Fixed::Newline);
                }
            }
            BlockKind::Heading => self.heading_tag(n, false),
            BlockKind::Blockquote => self.out.fixed(Fixed::QuoteEnd),
            BlockKind::List => {
                let ordered = self.doc.blocks.get(n).map(|block| block.ordered).unwrap_or(false);
                self.out.fixed(if ordered { Fixed::OrderedEnd } else { Fixed::BulletsEnd });
            }
            BlockKind::ListItem => self.out.fixed(Fixed::ItemEnd),
            BlockKind::CodeBlock | BlockKind::FencedCode => self.out.fixed(Fixed::PreCodeEnd),
            BlockKind::HtmlBlock => {
                if self.doc.blocks.get(n).map(|block| block.closed).unwrap_or(false) {
                    self.out.fixed(Fixed::Newline);
                }
            }
            BlockKind::Table => self.out.fixed(Fixed::TableEnd),
            BlockKind::TableHeader => {
                self.out.fixed(Fixed::HeadEnd);
                if tree.next(n) != NONE {
                    self.out.fixed(Fixed::Body);
                }
            }
            BlockKind::TableRow => {
                self.out.fixed(Fixed::RowEnd);
                if tree.next(n) == NONE {
                    self.out.fixed(Fixed::BodyEnd);
                }
            }
            BlockKind::TableCell => {
                let header = self.doc.kind(tree.parent(n)) == BlockKind::TableHeader;
                self.out.fixed(if header { Fixed::HeadCellEnd } else { Fixed::CellEnd });
            }
            BlockKind::Document | BlockKind::LinkRef | BlockKind::ThematicBreak => {}
        }
    }

    /// Writes the lines of a code block.
    fn code_lines(&mut self, n: usize) {
        let src = self.doc.src;
        for seg in self.doc.lines(n) {
            self.out.spaces(seg.pad);
            let bytes = seg.raw(src);
            self.out.text(bytes);
            if seg.newline && bytes.last().copied() != Some(b'\n') && (seg.pad != 0 || !bytes.is_empty()) {
                self.out.fixed(Fixed::Newline);
            }
        }
    }

    /// The `class` that names a fenced code block's language, if bluemonday lets it be one.
    fn language(&self, n: usize) -> Option<Vec<u8>> {
        let info = match self.doc.blocks.get(n).and_then(|block| block.info) {
            Some(info) => info.raw(self.doc.src),
            None => return None,
        };
        let end = crate::util::find_byte(info, b' ').unwrap_or(info.len());
        let mut class: Vec<u8> = b"language-".to_vec();
        class.extend_from_slice(&resolve(sub(info, 0, end)));
        if is_class(&class) { Some(class) } else { None }
    }

    /// Writes the inlines of the block `n`.
    fn inline_content(&mut self, n: usize) {
        let root = self.roots.get(n).copied().unwrap_or(NONE);
        if root == NONE {
            return;
        }
        self.in_cell = self.doc.kind(n) == BlockKind::TableCell;
        let inlines = self.inlines;
        let tree = &inlines.tree;
        let mut cur = tree.first(root);
        // Each inline is entered once and left once, so neither count reaches the number of inlines.
        let mut enters = tree.len();
        let mut leaves = tree.len();
        while cur != NONE && enters > 0 {
            enters -= 1;
            let descend = self.enter_inline(cur);
            let child = if descend { tree.first(cur) } else { NONE };
            if child != NONE {
                cur = child;
                continue;
            }
            loop {
                if leaves == 0 {
                    return;
                }
                leaves -= 1;
                self.leave_inline(cur);
                let next = tree.next(cur);
                if next != NONE {
                    cur = next;
                    break;
                }
                cur = tree.parent(cur);
                if cur == root || cur == NONE {
                    return;
                }
            }
        }
    }

    fn node(&self, n: usize) -> Option<&'a Node> {
        self.inlines.nodes.get(n)
    }

    /// Writes what an inline starts with. False if its children are written already, or are not to be.
    fn enter_inline(&mut self, n: usize) -> bool {
        let node = match self.node(n) {
            Some(node) => node,
            None => return false,
        };
        match node.kind {
            Kind::Text | Kind::Delimiter | Kind::Label => {
                let text = resolve(node.seg.raw(self.doc.src));
                self.out.spaces(node.seg.pad);
                self.out.text(&text);
                if node.hard || node.soft {
                    self.out.fixed(Fixed::Break);
                }
                false
            }
            Kind::CodeSpan => {
                self.out.fixed(Fixed::Code);
                let mut code: Vec<u8> = Vec::new();
                self.code_span_text(n, &mut code, true);
                self.out.text(&code);
                self.out.fixed(Fixed::CodeEnd);
                false
            }
            Kind::Emphasis => {
                self.out.fixed(if node.level == 2 { Fixed::Strong } else { Fixed::Em });
                true
            }
            Kind::Strikethrough => {
                self.out.fixed(Fixed::Del);
                true
            }
            Kind::Link => {
                let shown = self.open_link(node);
                self.links.push(shown);
                true
            }
            Kind::Image => {
                self.image(n, node);
                false
            }
            Kind::AutoLink => {
                self.auto_link(node);
                false
            }
            Kind::Checkbox => {
                self.out.fixed(if node.flag { Fixed::Checked } else { Fixed::Unchecked });
                false
            }
            Kind::RawHtml | Kind::Root => false,
        }
    }

    fn leave_inline(&mut self, n: usize) {
        let node = match self.node(n) {
            Some(node) => node,
            None => return,
        };
        match node.kind {
            Kind::Emphasis => self.out.fixed(if node.level == 2 { Fixed::StrongEnd } else { Fixed::EmEnd }),
            Kind::Strikethrough => self.out.fixed(Fixed::DelEnd),
            Kind::Link => {
                if self.links.pop() == Some(true) {
                    self.out.fixed(Fixed::LinkEnd);
                }
            }
            _ => {}
        }
    }

    /// Appends the text of the code span `n`. With `join`, a line's end becomes a space.
    fn code_span_text(&self, n: usize, out: &mut Vec<u8>, join: bool) {
        let src = self.doc.src;
        let inlines = self.inlines;
        let tree = &inlines.tree;
        let mut child = tree.first(n);
        // The children of a node are different nodes, so there are no more of them than inlines.
        let mut left = tree.len();
        while child != NONE && left > 0 {
            left -= 1;
            let seg = match self.node(child) {
                Some(node) => node.seg,
                None => break,
            };
            let bytes = seg.raw(src);
            let ends_line = join && matches!(bytes.last().copied(), Some(b'\n'));
            let stop = if ends_line { bytes.len() - 1 } else { bytes.len() };
            let mut i = 0usize;
            while i < stop {
                let c = bytes.get(i).copied().unwrap_or(0);
                // In a table, a backslash before a `|` is there for the table alone.
                if !(c == b'\\' && self.in_cell && has(&self.doc.escaped_pipes, seg.start.saturating_add(i))) {
                    out.push(c);
                }
                i += 1;
            }
            if ends_line {
                out.push(b' ');
            }
            child = tree.next(child);
        }
    }

    /// Writes a link's `<a>`, with the attributes that bluemonday keeps. False if none is left, and so no tag.
    fn open_link(&mut self, node: &Node) -> bool {
        let target = match self.inlines.targets.get(node.target) {
            Some(target) => target,
            None => return false,
        };
        let href = crate::url::sanitize(&crate::url::escape(&target.destination, true));
        let title = match &target.title {
            Some(title) => {
                let title = resolve(title);
                if is_plain(&title) { Some(title) } else { None }
            }
            None => None,
        };
        let mut tag = Tag::new(Element::Link);
        let linked = match &href {
            Some(href) => tag.address(Address::Href, href),
            None => false,
        };
        if !linked && title.is_none() {
            return false;
        }
        if let Some(title) = &title {
            tag.plain(Plain::Title, title);
        }
        if linked {
            tag.nofollow();
        }
        self.out.tag(tag);
        true
    }

    /// The text of the image `n`, as goldmark writes it into `alt`: the texts inside it, with a line break as
    /// the tag that it is elsewhere.
    fn alt(&self, n: usize) -> Vec<u8> {
        let src = self.doc.src;
        let inlines = self.inlines;
        let tree = &inlines.tree;
        let mut out: Vec<u8> = Vec::new();
        let mut cur = tree.first(n);
        // The walk visits each inline under the image once, so it takes no more steps than there are inlines.
        let mut left = tree.len();
        while cur != NONE && cur != n && left > 0 {
            left -= 1;
            let mut descend = true;
            if let Some(node) = self.node(cur) {
                match node.kind {
                    Kind::Text | Kind::Delimiter | Kind::Label => {
                        out.extend_from_slice(&resolve(node.seg.raw(src)));
                        if node.hard || node.soft {
                            out.extend_from_slice(b"<br>\n");
                        }
                    }
                    Kind::CodeSpan => {
                        self.code_span_text(cur, &mut out, false);
                        descend = false;
                    }
                    _ => {}
                }
            }
            cur = tree.after(n, cur, !descend);
        }
        out
    }

    fn image(&mut self, n: usize, node: &Node) {
        let target = match self.inlines.targets.get(node.target) {
            Some(target) => target,
            None => return,
        };
        let src = crate::url::sanitize(&crate::url::escape(&target.destination, true));
        let alt = self.alt(n);
        let alt = if is_plain(&alt) { Some(alt) } else { None };
        let title = match &target.title {
            Some(title) => {
                let title = resolve(title);
                if is_plain(&title) { Some(title) } else { None }
            }
            None => None,
        };
        let mut tag = Tag::new(Element::Image);
        let shown = match &src {
            Some(src) => tag.address(Address::Src, src),
            None => false,
        };
        if !shown && alt.is_none() && title.is_none() {
            return;
        }
        if let Some(alt) = &alt {
            tag.plain(Plain::Alt, alt);
        }
        if let Some(title) = &title {
            tag.plain(Plain::Title, title);
        }
        self.out.tag(tag);
    }

    fn auto_link(&mut self, node: &Node) {
        let label = Seg::new(node.seg.start, node.seg.stop).raw(self.doc.src);
        let mut url: Vec<u8> = Vec::new();
        if node.www {
            url.extend_from_slice(b"http://");
        }
        url.extend_from_slice(label);
        let escaped = crate::url::escape(&url, false);
        let mut href: Vec<u8> = Vec::new();
        if node.flag && !crate::util::starts_with_no_case(&escaped, b"mailto:") {
            href.extend_from_slice(b"mailto:");
        }
        href.extend_from_slice(&escaped);
        let mut tag = Tag::new(Element::Link);
        let linked = match crate::url::sanitize(&href) {
            Some(href) => tag.address(Address::Href, &href),
            None => false,
        };
        if linked {
            tag.nofollow();
            self.out.tag(tag);
        }
        self.out.text(label);
        if linked {
            self.out.fixed(Fixed::LinkEnd);
        }
    }
}
