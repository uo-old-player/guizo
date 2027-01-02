//! Independent windows only. The schedule may decline a patch for any reason.
//! The ordered driver then supplies the format verdict, including the first error.
use crate::{
    schedule::{self, Job},
    Failure,
};
use memmap2::Mmap;
use rattle_vcdiff_native::{delta, header, visit, Part};
use std::fs::{self, File};
use std::io::{self, IoSlice, Read, Seek, Write};
use std::path::Path;
use std::thread;

const MIB: usize = 1 << 20;
const VECTORS: usize = 128;

#[allow(unsafe_code)]
fn mapped(file: &File, size: u64) -> Option<Mmap> {
    if size > isize::MAX as u64 {
        return None;
    }
    // SAFETY: Only read-only handles to regular, stable input files enter
    // this CLI path. The caller must prevent external changes while decoding.
    // The only writable handle is exclusively created. Failed attempts drop
    // both mappings before the serial driver can open any alias for writing.
    let map = unsafe { Mmap::map(file) }.ok()?;
    (map.len() as u64 == size).then_some(map)
}

pub fn apply(
    source: &File,
    length: u64,
    patch: &File,
    patch_len: u64,
    path: &Path,
    limit: usize,
) -> Result<bool, Failure> {
    if patch_len == 0 {
        return Ok(false);
    }
    #[cfg(windows)]
    if path
        .to_str()
        .is_some_and(|s| s.eq_ignore_ascii_case("NUL") || s.eq_ignore_ascii_case(r"\\.\NUL"))
    {
        return Ok(false);
    }
    let Some(bytes) = mapped(patch, patch_len) else {
        return Ok(false);
    };
    let mut rest = header(&bytes)?;
    let mut jobs = Vec::new();
    let (mut total, mut cost) = (0usize, 0usize);
    while !rest.is_empty() {
        // Layout errors here can follow a bad instruction or checksum in
        // a previous job. A schedule error must never escape as a verdict.
        let Ok(job) = schedule::next_job(&mut rest, limit - total, jobs.len()) else {
            return Ok(false);
        };
        if (job.offset + job.length) as u64 > length {
            return Ok(false);
        }
        cost = cost.saturating_add(job.cost);
        total += job.size;
        jobs.push(job);
    }
    let map = if length == 0 {
        None
    } else {
        let Some(map) = mapped(source, length) else {
            return Ok(false);
        };
        Some(map)
    };
    let dict = map.as_deref().unwrap_or_default();
    // Never truncate an existing file, even if the name refers to the
    // dictionary, patch, a symlink or a pipe. Fall back on any open error.
    let Ok(mut out) = File::create_new(path) else {
        return Ok(false);
    };
    let workers = if total <= 64 * MIB || jobs.len() == 1 {
        1
    } else {
        let cap = if cost > (total / 128) * 3 {
            4
        } else if total <= 320 * MIB {
            3
        } else {
            2
        };
        thread::available_parallelism()
            .map_or(1, |n| n.get())
            .min(cap)
            .min(jobs.len())
    };
    let result = if workers > 1 {
        distribute(dict, &jobs, &out, 0, workers)
    } else {
        serial(dict, &jobs, &mut out)
    };
    match result {
        Ok(()) => Ok(true),
        Err(Failure::Decode(e)) => {
            // All workers joined. Drop first so cleanup also works on Windows.
            // As with the Linux driver, directory entries must remain stable.
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                let opened = out.metadata()?;
                let named = fs::symlink_metadata(path)?;
                if (opened.dev(), opened.ino()) != (named.dev(), named.ino()) {
                    return Err(io::Error::other("destination changed during decode").into());
                }
            }
            drop(out);
            fs::remove_file(path)?;
            // An earlier worker might have stopped at a write error, leaving
            // an unchecked gap. Only a serial pass can settle that ordering.
            if workers > 1 {
                Ok(false)
            } else {
                Err(e.into())
            }
        }
        Err(e) => Err(e),
    }
}

// Failures are combined in patch order after joining every worker. Each
// worker owns a disjoint file range, including any zero-length windows.
fn distribute(
    dict: &[u8],
    jobs: &[Job<'_>],
    dest: &File,
    at: u64,
    workers: usize,
) -> Result<(), Failure> {
    if workers <= 1 || jobs.len() < 2 {
        return group(dict, jobs, dest, at);
    }
    let (index, size) = schedule::split(jobs, workers);
    if index == 0 || index == jobs.len() {
        return group(dict, jobs, dest, at);
    }
    let (head, tail) = jobs.split_at(index);
    thread::scope(|scope| {
        let Ok(worker) = thread::Builder::new().spawn_scoped(scope, || group(dict, head, dest, at))
        else {
            return group(dict, jobs, dest, at);
        };
        let rest = distribute(dict, tail, dest, at + size as u64, workers - 1);
        let earlier = worker
            .join()
            .map_err(|_| io::Error::other("decoder worker panicked"))?;
        match (earlier, rest) {
            (Ok(()), result) => result,
            (Err(Failure::Io(_)), Err(Failure::Decode(e))) => Err(e.into()),
            (error, _) => error,
        }
    })
}

fn group(dict: &[u8], jobs: &[Job<'_>], dest: &File, mut pos: u64) -> Result<(), Failure> {
    let mut buf = vec![0; jobs.iter().map(|j| j.size).max().unwrap_or(0)];
    for job in jobs {
        let source = &dict[job.offset..job.offset + job.length];
        let n = delta::<0>(source, job.delta, &mut buf, job.checked)?;
        write_at(dest, &buf[..n], pos)?;
        pos += n as u64;
    }
    Ok(())
}

#[cfg(unix)]
fn write_at(file: &File, bytes: &[u8], offset: u64) -> io::Result<()> {
    use std::os::unix::fs::FileExt;
    file.write_all_at(bytes, offset)
}

#[cfg(windows)]
fn write_at(file: &File, mut bytes: &[u8], mut offset: u64) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    // Concurrent workers always pass an explicit offset. No worker relies
    // on the cursor Windows updates after each synchronous positioned write.
    while !bytes.is_empty() {
        match file.seek_write(bytes, offset) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(n) => {
                bytes = &bytes[n..];
                offset += n as u64;
            }
        }
    }
    Ok(())
}

fn serial(dict: &[u8], jobs: &[Job<'_>], dest: &mut File) -> Result<(), Failure> {
    let mut buf = Vec::new();
    for job in jobs {
        let source = &dict[job.offset..job.offset + job.length];
        let mut body = job.delta;
        let (_, data, codes, _) = schedule::dimensions(&mut body)?;
        // For a plain, sparse edit, send validated literal and dictionary
        // slices straight to the output. The plan budget counts code bytes.
        // Require at least 128 output bytes per code byte. Dense windows
        // avoid allocating a descriptor for each tiny copy.
        if !job.checked && codes <= (job.size / 128).min(128 * 1024) && job.size >= 32 * 1024 {
            let (literal, tail) = body.split_at(data);
            let (instructions, addresses) = tail.split_at(codes);
            let mut parts = Vec::with_capacity(codes.min(4096));
            visit::<Failure>(
                source.len(),
                job.size,
                literal,
                instructions,
                addresses,
                |part| {
                    parts.push(part);
                    Ok(())
                },
            )?;
            if gather(source, &parts, dest, &mut buf)? {
                continue;
            }
        }
        if buf.len() < job.size {
            if buf.capacity() < job.size {
                buf = vec![0; job.size];
            } else {
                buf.resize(job.size, 0);
            }
        }
        let n = delta::<0>(source, job.delta, &mut buf, job.checked)?;
        dest.write_all(&buf[..n])?;
    }
    Ok(())
}

// Consume short writes, including one ending partway through a descriptor.
fn send(out: &mut File, mut list: &mut [IoSlice<'_>]) -> io::Result<()> {
    while !list.is_empty() {
        match out.write_vectored(list) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(n) => IoSlice::advance_slices(&mut list, n),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

fn repeated(dest: &mut File, seed: &[u8], mut n: usize, buf: &mut Vec<u8>) -> io::Result<()> {
    if n <= seed.len() {
        return dest.write_all(&seed[..n]);
    }
    let tile = if seed.len() < 4096 {
        let cap = n.min(32768);
        buf.clear();
        buf.extend_from_slice(seed);
        while buf.len() < cap {
            let take = (cap - buf.len()).min(buf.len());
            buf.extend_from_within(..take);
        }
        if n == cap {
            return dest.write_all(buf);
        }
        &buf[..cap - cap % seed.len()]
    } else {
        seed
    };
    while n >= tile.len() {
        let count = (n / tile.len()).min(VECTORS);
        let mut list = [IoSlice::new(tile); VECTORS];
        send(dest, &mut list[..count])?;
        n -= tile.len() * count;
    }
    dest.write_all(&tile[..n])
}

fn gather(
    source: &[u8],
    parts: &[Part<'_>],
    dest: &mut File,
    buf: &mut Vec<u8>,
) -> io::Result<bool> {
    // A short list of target references can read back just the seeds of
    // repeated patterns. Decide before emitting anything so the dense
    // fallback never appends a second copy of a partially written window.
    let (mut reads, mut bytes) = (0, 0);
    for &part in parts {
        if let Part::Back(distance, n) = part {
            reads += 1;
            bytes += distance.min(n);
            if reads > 8 || bytes > MIB {
                return Ok(false);
            }
        }
    }
    // Windows' regular File writes one slice at a time. Use the block
    // decoder for scattered edits there instead of one syscall per piece.
    if cfg!(windows) && parts.len() > 64 {
        return Ok(false);
    }
    let mut list = [IoSlice::new(&[]); VECTORS];
    let mut first = 0;
    while first < parts.len() {
        match parts[first] {
            Part::Tile(seed, n) => repeated(dest, seed, n, buf)?,
            Part::Fill(b, n) => repeated(dest, &[b], n, buf)?,
            Part::Back(_, 0) => (),
            Part::Back(distance, n) => {
                // visit established 0 < distance <= this window's prefix.
                // The output is a fresh read/write file, private to serial().
                let mut seed = vec![0; distance.min(n)];
                dest.seek_relative(-(distance as i64))?;
                dest.read_exact(&mut seed)?;
                if distance > seed.len() {
                    dest.seek_relative((distance - seed.len()) as i64)?;
                }
                repeated(dest, &seed, n, buf)?;
            }
            _ => {
                // The dictionary is mapped, so the entire range is resident
                // in the address space. Use v2's cached batch limit.
                let (next, _, _) =
                    schedule::batch(parts, first, true).ok_or(io::ErrorKind::InvalidData)?;
                let mut used = 0;
                for &part in &parts[first..next] {
                    let bytes = match part {
                        Part::Literal(s) => s,
                        Part::Read(a, n) => schedule::read_span(source, 0, a, n)
                            .ok_or(io::ErrorKind::InvalidData)?,
                        _ => return Err(io::ErrorKind::InvalidData.into()),
                    };
                    if !bytes.is_empty() {
                        list[used] = IoSlice::new(bytes);
                        used += 1;
                    }
                }
                send(dest, &mut list[..used])?;
                first = next;
                continue;
            }
        }
        first += 1;
    }
    Ok(true)
}
