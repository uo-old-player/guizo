// SOURCE PATCH EXPECTED OUTPUT COUNT. Emit one elapsed nanosecond count per decode.
use std::time::Instant;
use std::{env, fs, io};

fn run() -> io::Result<u8> {
    let mut args = env::args_os();
    let _name = args.next();
    let (Some(src), Some(delta), Some(target), Some(output), Some(count), None) = (
        args.next(),
        args.next(),
        args.next(),
        args.next(),
        args.next(),
        args.next(),
    ) else {
        return Ok(2);
    };
    let Some(text) = count.as_os_str().to_str() else {
        return Ok(2);
    };
    let Ok(rounds) = text.parse::<usize>() else {
        return Ok(2);
    };
    if rounds == 0 {
        return Ok(2);
    }
    let source = fs::read(src)?;
    let patch = fs::read(delta)?;
    let expected = fs::read(target)?;
    let mut bytes = vec![0; expected.len()];
    for i in 0..rounds {
        bytes.fill(if i % 2 == 0 { 165 } else { 90 });
        let start = Instant::now();
        let result =
            rattle_vcdiff_native::decode(source.as_slice(), patch.as_slice(), bytes.as_mut_slice());
        let elapsed = Instant::now().duration_since(start);
        let Ok(written) = result else {
            return Ok(1);
        };
        if written != expected.len() || bytes.as_slice() != expected.as_slice() {
            return Ok(4);
        }
        println!("{}", elapsed.as_nanos());
    }
    fs::write(output, bytes.as_slice())?;
    Ok(0)
}

fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(run().unwrap_or(3))
}
