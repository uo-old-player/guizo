//! Portable file driver. This Rust build is outside the Linux proof.
#![deny(unsafe_code, unsafe_op_in_unsafe_fn)]

mod parallel;
mod schedule;

mod stream;
use rattle_vcdiff_native::DecodeError;
use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

const DEFAULT_LIMIT: usize = 64 << 20;

#[derive(Debug)]
enum Failure {
    Decode(DecodeError),
    Io(io::Error),
}

impl From<DecodeError> for Failure {
    fn from(error: DecodeError) -> Self {
        Self::Decode(error)
    }
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

const USAGE: &str =
    "Usage: rattle-vcdiff-native SOURCE PATCH OUTPUT [CAPACITY_BYTES | --max-output-bytes BYTES]";
fn usage() -> ExitCode {
    let _ = writeln!(io::stderr(), "{USAGE}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    if args.len() == 1 {
        match args.next().and_then(|s| s.into_string().ok()).as_deref() {
            Some("--help" | "-h") => {
                println!("{USAGE}\nApply an uncompressed VCDIFF v0 patch. Application headers and Adler-32 checksums are supported. The output limit defaults to 64 MiB.\nUse a new output path and verify the result before installation.");
            }
            Some("--version" | "-V") => println!(
                "rattle-vcdiff-native {} (Rust preview)",
                env!("CARGO_PKG_VERSION")
            ),
            _ => return usage(),
        }
        return ExitCode::SUCCESS;
    }
    let (Some(old), Some(patch), Some(output)) = (args.next(), args.next(), args.next()) else {
        return usage();
    };
    let mut cap = args.next();
    if cap.as_deref() == Some(std::ffi::OsStr::new("--max-output-bytes")) {
        cap = args.next();
        if cap.is_none() {
            return usage();
        }
    }
    if args.next().is_some() {
        return usage();
    }
    let limit = match cap {
        None => DEFAULT_LIMIT,
        Some(arg) => match arg.to_str().and_then(|s| s.parse::<usize>().ok()) {
            Some(n) => n,
            None => return usage(),
        },
    };
    match stream::apply(old.as_ref(), patch.as_ref(), output.as_ref(), limit) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Decode(error)) => {
            let _ = writeln!(io::stderr(), "ERR:{error:?}");
            ExitCode::from(1)
        }
        Err(Failure::Io(e)) => {
            let _ = writeln!(io::stderr(), "File error: {e}");
            ExitCode::from(3)
        }
    }
}
