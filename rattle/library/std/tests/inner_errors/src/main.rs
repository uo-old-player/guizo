// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// The error inside an `io::Error`: lent, taken out, and asked for by its own type.

use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
struct Refused {
    code: u32,
    cause: Option<Missing>,
}

#[derive(Debug, PartialEq)]
struct Missing(String);

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "refused with {}", self.code)
    }
}

impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} is missing", self.0)
    }
}

impl Error for Refused {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.cause {
            Some(cause) => Some(cause),
            None => None,
        }
    }
}

impl Error for Missing {}

fn refused(code: u32) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, Refused { code, cause: None })
}

/// How a caller reads a code back.
fn code_of(error: &io::Error) -> Option<u32> {
    error.get_ref()?.downcast_ref::<Refused>().map(|it| it.code)
}

fn load(step: u32) -> io::Result<u32> {
    if step == 2 {
        Err(refused(step))?
    }
    Ok(step)
}

fn main() {
    let error = refused(7);
    println!("{error} {:?} {:?} {:?}", error.kind(), error.raw_os_error(), code_of(&error));
    println!("{}", error.get_ref().is_some_and(|it| it.is::<Refused>()));
    println!("{}", error.get_ref().is_some_and(|it| it.is::<Missing>()));
    println!("{}", error.source().is_none());

    // The box comes out as it went in.
    let inner = error.into_inner().unwrap();
    println!("{inner}");
    let inner: Box<Refused> = inner.downcast().unwrap();
    println!("{}", inner.code);

    // The cause of the one inside is the cause of the `io::Error`.
    let caused = io::Error::other(Refused { code: 8, cause: Some(Missing("a key".to_string())) });
    println!("{caused} {:?} {}", caused.kind(), caused.source().unwrap());

    // `downcast` gives the error back when the type is another one.
    let caused = caused.downcast::<Missing>().unwrap_err();
    println!("{caused} {:?}", caused.kind());
    let taken = caused.downcast::<Refused>().unwrap();
    println!("{} {:?}", taken.code, taken.cause);

    // One made from a text has no type a caller can name, and still has an error inside.
    let text = io::Error::new(io::ErrorKind::InvalidData, "bad header");
    println!("{text} {} {:?}", text.get_ref().is_some(), code_of(&text));
    println!("{}", text.get_ref().unwrap());
    println!("{}", text.into_inner().unwrap());
    let owned = io::Error::other(format!("bad {}", "tail"));
    println!("{owned}");
    println!("{}", owned.into_inner().unwrap());

    // The system's errors and a bare kind have none.
    let system = io::Error::from_raw_os_error(2);
    println!("{} {}", system.get_ref().is_none(), system.source().is_none());
    println!("{:?}", system.downcast::<Refused>().unwrap_err().raw_os_error());
    let bare = io::Error::from(io::ErrorKind::TimedOut);
    println!("{} {}", bare.get_ref().is_none(), bare.into_inner().is_none());

    // An `io::Error` inside another one.
    let outer = io::Error::new(io::ErrorKind::Other, refused(9));
    let inside = outer.get_ref().unwrap().downcast_ref::<io::Error>().unwrap();
    println!("{outer} {:?} {:?}", inside.kind(), code_of(inside));

    println!("{:?} {:?}", load(1).ok(), load(2).err().as_ref().and_then(code_of));
}
