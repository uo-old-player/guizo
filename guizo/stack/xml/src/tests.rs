// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use crate::{parse, parse_text, write, Element, Event, Limits, Name, Node, Reader, What, DEEPEST};

fn read(text: &str) -> Element {
    parse_text(text, Limits::default()).unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn refused(text: &str) -> What {
    parse_text(text, Limits::default()).expect_err(text).what
}

#[test]
fn a_document_is_read_into_a_tree() {
    let root = read("<?xml version=\"1.0\"?>\n<!-- a note --><list day='1 &lt; 2'>\n  <item n=\"1\">milk &amp; <b>bread</b>!</item><item/></list>\n");
    assert_eq!((root.name.local.as_str(), root.attribute("day")), ("list", Some("1 < 2")));
    let items: Vec<&Element> = root.elements().collect();
    assert_eq!(items.len(), 2);
    assert_eq!((items[0].attribute("n"), items[0].text().as_str()), (Some("1"), "milk & !"));
    assert_eq!(items[0].child("b").unwrap().text(), "bread");
    assert_eq!(root.children[0], Node::Text("\n  ".to_string()));
    assert_eq!(items[1], &Element::new(Name::new("item")));
    assert!(root.child("nothing").is_none() && root.attribute("nothing").is_none());
}

#[test]
fn text_is_one_piece_whatever_splits_it() {
    let root = read("<a>one<!-- - -->&#x20;two<![CDATA[ <&]]>]]&gt;<?go now?>\r\nthree\r&#13;</a>");
    assert_eq!(root.children, [Node::Text("one two <&]]>\nthree\n\r".to_string())]);
    let root = read("<a b='x\r\ny\tz&#10;&#9;\n'/>");
    assert_eq!(root.attribute("b"), Some("x y z\n\t "));
}

#[test]
fn a_reader_gives_the_pieces_in_order() {
    let mut reader = Reader::new("<a><b/>x</a>", Limits::default()).unwrap();
    let mut seen = String::new();
    while let Some(event) = reader.next().unwrap() {
        match event {
            Event::Start(name, _) => seen += &format!("<{}", name.local),
            Event::Text(text) => seen += &text,
            Event::End => seen += ">",
        }
    }
    assert_eq!(seen, "<a<b>x>");
    assert_eq!(reader.next(), Ok(None));
}

#[test]
fn a_document_type_and_its_entities_are_refused() {
    // A billion laughs, and a file of the machine.
    assert_eq!(refused("<!DOCTYPE a [<!ENTITY b \"bb\"><!ENTITY c \"&b;&b;\">]><a>&c;</a>"), What::Dtd);
    assert_eq!(refused("<!DOCTYPE a SYSTEM \"file:///etc/passwd\"><a/>"), What::Dtd);
    assert_eq!(refused("<a><!DOCTYPE a></a>"), What::Dtd);
    assert_eq!(refused("<a>&nbsp;</a>"), What::Entity("nbsp".to_string()));
    assert_eq!(refused("<a b='&c;'/>"), What::Entity("c".to_string()));
}

#[test]
fn what_is_not_xml_is_refused() {
    for text in [
        "", " ", "a", "<a>", "<a", "<a ", "<a b", "<a b=", "<a b=c/>", "<a b='c", "<a b='c'c='d'/>", "<a b='<'/>", "<a b='1' b='2'/>", "</a>",
        "<a></b>", "<a></a", "<a/><b/>", "<a/>x", "x<a/>", "<a/>&#32;", "< a/>", "<a>]]></a>", "<a>&</a>", "<a>&;</a>", "<a>& ;</a>", "<a>&#;</a>",
        "<a>&#x;</a>", "<a>&#0;</a>", "<a>&#xD800;</a>", "<a>&#+65;</a>", "<a>&#x110000;</a>", "<a>&#99999999999999999999;</a>", "<a>\u{1}</a>",
        "<a>\u{ffff}</a>", "<a><!-- -- --></a>", "<a><!-- --->", "<a><!-- x</a>", "<a><?xml x?></a>", "<?XML x?><a/>", "<a><? x?></a>",
        "<a><?x</a>", "<a><?x+y?></a>", "<a/><?x:y?>", "<![CDATA[x]]><a/>", "<a><![CDATA[x</a>", "<a><![cdata[x]]></a>", "<1a/>", "<-a/>", "<a:b:c/>", "<:a/>",
        "<a:/>", "<a/ >", "<a / >", "<a></ a>", " <?xml version='1.0'?><a/>", "<?xml?><a/>", "<?xml encoding='UTF-8'?><a/>", "<?xml version='2.0'?><a/>",
        "<?xml version='1.0' standalone='maybe'?><a/>", "<?xml version='1.0' standalone='yes' encoding='UTF-8'?><a/>", "<?xml version='1.0'encoding='UTF-8'?><a/>",
        "<?xml version='1.0'", "<!ELEMENT a><a/>", "<a><!></a>", "<a b=''/ >",
    ] {
        assert!(matches!(refused(text), What::Broken(_)), "{text}: {:?}", refused(text));
    }
}

#[test]
fn a_name_has_the_namespace_that_its_place_gives_it() {
    let root = read("<a xmlns='urn:1' xmlns:p='urn:2' b='' p:b='' xml:lang='pt'><p:c xmlns:p='urn:3'><p:d/></p:c><p:e/><f xmlns=''/></a>");
    let space = |it: &Element| it.name.space.as_deref().map(str::to_string);
    assert_eq!(space(&root).as_deref(), Some("urn:1"));
    let spaces: Vec<_> = root.attributes.iter().map(|it| it.name.space.as_deref()).collect();
    assert_eq!(spaces, [None, Some("urn:2"), Some("http://www.w3.org/XML/1998/namespace")]);
    let c = root.child("c").unwrap();
    assert_eq!((space(c).as_deref(), space(c.child("d").unwrap()).as_deref()), (Some("urn:3"), Some("urn:3")));
    assert_eq!(space(root.child("e").unwrap()).as_deref(), Some("urn:2"));
    assert_eq!(space(root.child("f").unwrap()), None);

    assert_eq!(refused("<p:a/>"), What::Prefix("p".to_string()));
    assert_eq!(refused("<a p:b=''/>"), What::Prefix("p".to_string()));
    assert_eq!(refused("<a><b xmlns:p='urn:1'/><p:c/></a>"), What::Prefix("p".to_string()));
    for text in [
        "<a xmlns:p='urn:1' xmlns:q='urn:1' p:b='' q:b=''/>", "<a xmlns:p=''/>", "<a xmlns:xml='urn:1'/>", "<a xmlns:xmlns='urn:1'/>",
        "<a xmlns:p='http://www.w3.org/XML/1998/namespace'/>", "<a xmlns='http://www.w3.org/2000/xmlns/'/>",
    ] {
        assert!(matches!(refused(text), What::Broken(_)), "{text}");
    }
}

#[test]
fn the_encoding_of_the_first_line_counts() {
    let latin = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><a b='\xe7'>S\xe3o</a>";
    let root = parse(latin, Limits::default()).unwrap();
    assert_eq!((root.attribute("b"), root.text().as_str()), (Some("ç"), "São"));
    assert_eq!(parse("\u{feff}<a>é</a>".as_bytes(), Limits::default()).unwrap().text(), "é");
    let far = format!("<?xml version='1.0' {} encoding='latin1'?><a>\u{c3}\u{a9}</a>", " ".repeat(5000));
    let bytes: Vec<u8> = far.chars().map(|c| c as u8).collect();
    assert_eq!(parse(&bytes, Limits::default()).unwrap().text(), "\u{c3}\u{a9}");
    let what = |bytes: &[u8]| parse(bytes, Limits::default()).unwrap_err().what;
    assert_eq!(what(b"<?xml version='1.0' encoding='Shift_JIS'?><a/>"), What::Encoding("Shift_JIS".to_string()));
    assert_eq!(what(b"\xff\xfe<\0a\0/\0>\0"), What::Encoding("UTF-16".to_string()));
    assert_eq!(what(b"<\0a\0/\0>\0"), What::Encoding("UTF-16".to_string()));
    assert_eq!(what(b"<a>\xe7</a>"), What::Broken("bytes that are not UTF-8"));
}

#[test]
fn an_error_says_where() {
    let error = parse_text("<a>\n  <é>\n  é</b></a>", Limits::default()).unwrap_err();
    assert_eq!((error.line, error.column), (3, 7));
    assert_eq!(error.to_string(), "line 3, column 7: an end that is not of the last element");
    let error = parse(b"<a>\n\xc3\xa9\xe7</a>", Limits::default()).unwrap_err();
    assert_eq!((error.line, error.column), (2, 2));
}

#[test]
fn the_limits_hold() {
    let deep = |depth: usize| format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth));
    let limits = Limits { depth: 3, parts: 10 };
    assert!(parse_text(&deep(3), limits).is_ok());
    assert_eq!(parse_text(&deep(4), limits).unwrap_err().what, What::TooDeep);
    assert!(parse_text("<a b='' c=''>x<d/>x<d/>x<d/>x</a>", limits).is_ok());
    assert_eq!(parse_text("<a b='' c='' d=''>x<d/>x<d/>x<d/>x</a>", limits).unwrap_err().what, What::TooMany);
    // The deepest tree is built, written and dropped, and no limit lets a deeper one in.
    let limits = Limits { depth: usize::MAX, parts: usize::MAX };
    let tree = parse_text(&deep(DEEPEST), limits).unwrap();
    assert_eq!(parse_text(&write(&tree).unwrap(), limits).unwrap(), tree);
    assert_eq!(parse_text(&deep(DEEPEST + 1), limits).unwrap_err().what, What::TooDeep);
    assert!(write(&Element::new(Name::new("a")).holding(tree)).is_err());
}

#[test]
fn many_attributes_of_one_long_address_take_little_time() {
    let mut text = format!("<a xmlns:p='{}'", "u".repeat(300_000));
    for number in 0..50_000 {
        text += &format!(" p:a{number}=''");
    }
    text += "/>";
    // Hashing the address for each attribute would be fifteen billion bytes.
    assert_eq!(read(&text).attributes.len(), 50_000);
}

#[test]
fn what_is_written_reads_back_the_same() {
    let odd = "a < b > c & \"d\" 'e'\r\n\t ]]> é \u{10ffff}";
    let mut tree = Element::new(Name::within("urn:1", "", "a"))
        .with("plain", odd)
        .saying(odd)
        .holding(Element::new(Name::new("none")))
        .holding(Element::new(Name::within("urn:2", "p", "b")).holding(Element::new(Name::within("urn:3", "p", "c"))));
    tree.attributes.push(crate::Attribute { name: Name::within("urn:2", "p", "x"), value: String::new() });
    let text = write(&tree).unwrap();
    assert_eq!(read(&text), tree, "{text}");
    assert_eq!(
        write(&Element::new(Name::within("urn:1", "", "a")).with("b", "1").holding(Element::new(Name::within("urn:1", "", "c")).saying("&"))).unwrap(),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<a xmlns=\"urn:1\" b=\"1\"><c>&amp;</c></a>\n"
    );
}

#[test]
fn what_xml_cannot_say_is_not_written() {
    let a = || Element::new(Name::new("a"));
    let bad = [
        Element::new(Name::new("")),
        Element::new(Name::new("a b")),
        Element::new(Name::new("a><b")),
        Element::new(Name::new("a:b")),
        a().with("xmlns", "urn:1"),
        a().with("b", "1").with("b", "2"),
        a().with("b", "\0"),
        a().saying("\u{b}"),
        Element::new(Name { space: None, prefix: "p".to_string(), local: "a".to_string() }),
        Element::new(Name::within("urn:1", "xml", "a")),
        Element::new(Name::within("urn:1", "xmlns", "a")),
        // The prefix of the element can't mean two things in one place.
        Element { attributes: vec![crate::Attribute { name: Name::within("urn:2", "p", "b"), value: String::new() }], ..Element::new(Name::within("urn:1", "p", "a")) },
        Element { attributes: vec![crate::Attribute { name: Name::within("urn:2", "", "b"), value: String::new() }], ..a() },
    ];
    for tree in bad {
        assert!(write(&tree).is_err(), "{tree:?}");
    }
}

#[test]
fn a_changed_or_cut_document_never_ends_the_program() {
    let text = "<?xml version='1.0' encoding='UTF-8'?><a xmlns:p='u'><p:b c='&#233;'>é&lt;<![CDATA[x]]></p:b><!--n--><?i t?></a>".as_bytes();
    let mut good = 0;
    for place in 0..text.len() {
        assert!(parse(&text[..place], Limits::default()).is_err());
        for with in b"<>&;'\"=/!?-[]: \0x\x80\xff" {
            let mut changed = text.to_vec();
            changed[place] = *with;
            if let Ok(tree) = parse(&changed, Limits::default()) {
                assert_eq!(read(&write(&tree).unwrap()), tree);
                good += 1;
            }
        }
    }
    assert!(good > 100, "{good}");
}
