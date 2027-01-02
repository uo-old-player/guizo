//! Serial fallback for prior-target windows, aliases, devices and oversized frames.
//! A checked window needs real bytes, so its output remains private until success.
#![forbid(unsafe_code)]
use crate::{parallel, schedule, Failure};
use rattle_vcdiff_native::{
    byte, checksum_word, decode, digest, header, number, piece, visit, DecodeError, Part,
};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const BLOCK: usize = 2 * 1024 * 1024;
const HISTORY_BLOCK: usize = 8 * 1024 * 1024;
const PAGE: usize = 32 * 1024;
const SLOTS: usize = 256;

// Windows accepts reads and writes on NUL but refuses file information
// queries. Always ask the open handle first. An ordinary file named NUL
// (including a verbatim path) must still have normal file semantics.
fn regular_file(file: &File, _path: &Path) -> io::Result<Option<fs::Metadata>> {
    match file.metadata() {
        Ok(meta) => Ok(meta.is_file().then_some(meta)),
        #[cfg(windows)]
        Err(e)
            if e.raw_os_error() == Some(1)
                && _path.to_str().is_some_and(|s| {
                    s.eq_ignore_ascii_case("NUL") || s.eq_ignore_ascii_case(r"\\.\NUL")
                }) =>
        {
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

enum Event<'a> {
    Emit(Part<'a>),
    Start,
    Verify(u32),
}

// None means a preflight encountered a checksum. Never scan ahead and
// report a later window error in preference to this checksum.
fn walk<'a, E: From<DecodeError>>(
    source_len: u64,
    patch: &'a [u8],
    limit: usize,
    preflight: bool,
    mut emit: impl FnMut(Event<'a>) -> Result<(), E>,
) -> Result<Option<usize>, E> {
    let mut rest = header(patch)?;
    let mut written = 0usize;
    while !rest.is_empty() {
        let indicator = byte(&mut rest)?;
        if indicator > 7 {
            return Err(DecodeError::UnsupportedFeature.into());
        }
        let flag = indicator & 3;
        let checked = indicator & 4 != 0;
        let (dictionary, offset) = match flag {
            0 => (0, 0),
            1 | 2 => {
                let len = number(&mut rest)?;
                let pos = number(&mut rest)?;
                let bound = if flag == 1 {
                    source_len
                } else {
                    written as u64
                };
                if (pos + len) as u64 > bound {
                    return Err(DecodeError::InvalidWindowBounds.into());
                }
                (len, pos)
            }
            3 => return Err(DecodeError::InvalidWindowBounds.into()),
            _ => return Err(DecodeError::UnsupportedFeature.into()),
        };
        let length = number(&mut rest)?;
        let mut body = piece(&mut rest, length)?;
        let (size, data, codes, addresses) = schedule::dimensions(&mut body)?;
        let extra = if checked { 4 } else { 0 };
        if extra + data + codes + addresses != body.len() {
            return Err(DecodeError::InvalidWindowBounds.into());
        }
        if size > limit - written {
            return Err(DecodeError::OutputTooSmall.into());
        }
        let expected = if checked {
            if preflight {
                return Ok(None);
            }
            emit(Event::Start)?;
            Some(checksum_word(piece(&mut body, 4)?))
        } else {
            None
        };
        let (data, body) = body.split_at(data);
        let (codes, addresses) = body.split_at(codes);
        let mut pos = written;
        visit(dictionary, size, data, codes, addresses, |part| {
            // A prior-target dictionary is a fixed range in the completed
            // output. The distance to it changes as this window grows.
            let op = match part {
                Part::Read(a, n) if flag == 2 => Part::Back(pos - (offset + a), n),
                Part::Read(a, n) => Part::Read(offset + a, n),
                other => other,
            };
            pos += match op {
                Part::Literal(s) => s.len(),
                Part::Read(_, n) | Part::Back(_, n) | Part::Fill(_, n) | Part::Tile(_, n) => n,
            };
            emit(Event::Emit(op))
        })?;
        debug_assert_eq!(pos - written, size);
        if let Some(word) = expected {
            emit(Event::Verify(word))?;
        }
        written = pos;
    }
    Ok(Some(written))
}

// Sparse updates can declare a multi-gigabyte source segment and copy only
// a handful of bytes. Cache small reads by absolute position across windows.
struct Source<R> {
    file: R,
    length: u64,
    pages: Vec<(u64, Vec<u8>)>,
}

impl<R: Read + Seek> Source<R> {
    fn read(&mut self, mut at: u64, mut dest: &mut [u8]) -> io::Result<()> {
        if dest.len() >= PAGE {
            self.file.seek(SeekFrom::Start(at))?;
            return self.file.read_exact(dest);
        }
        while !dest.is_empty() {
            let index = at / PAGE as u64;
            let base = index * PAGE as u64;
            let (tag, buf) = &mut self.pages[index as usize % SLOTS];
            if *tag != base {
                self.file.seek(SeekFrom::Start(base))?;
                buf.resize((self.length - base).min(PAGE as u64) as usize, 0);
                self.file.read_exact(buf)?;
                *tag = base;
            }
            let available = &buf[(at - base) as usize..];
            let n = available.len().min(dest.len());
            dest[..n].copy_from_slice(&available[..n]);
            dest = &mut dest[n..];
            at += n as u64;
        }
        Ok(())
    }
}

// Never truncate a potential alias while reading the old file. Use a private
// staging file for large in-place updates, including case-only aliases.
struct Staging(PathBuf);

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn scratch(dir: &Path) -> io::Result<(File, Staging)> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    for i in 0..64 {
        let path = dir.join(format!(
            ".rattle-vcdiff-{}-{stamp:x}-{i}.tmp",
            std::process::id()
        ));
        match options.open(&path) {
            Ok(file) => return Ok((file, Staging(path))),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

struct Output {
    // Drop the file handle before removing its name on Windows.
    file: Option<File>,
    staging: Option<Staging>,
    flushed: usize,
    block: Vec<u8>,
    capacity: usize,
    // Start index of the not-yet-summed suffix in the current block.
    checksum: Option<(usize, u32)>,
}

impl Output {
    fn new(
        path: &Path,
        size: usize,
        history: bool,
        input: Option<&fs::Metadata>,
    ) -> io::Result<Self> {
        let capacity = if history { HISTORY_BLOCK } else { BLOCK };
        let mut out = Self {
            file: None,
            staging: None,
            flushed: 0,
            block: Vec::with_capacity(size.min(capacity)),
            capacity,
            checksum: None,
        };
        if size <= capacity {
            return Ok(out);
        }

        // Do not open a pipe twice or seek on it. Stage only when a later
        // instruction might need to read the bytes already written to it.
        if let Ok(meta) = fs::metadata(path) {
            if meta.is_dir() {
                return Err(io::ErrorKind::IsADirectory.into());
            }
            if !meta.is_file() {
                if history {
                    out.stage(&std::env::temp_dir())?;
                } else {
                    out.file = Some(OpenOptions::new().write(true).open(path)?);
                }
                return Ok(out);
            }
        }

        // Inspect the open file before truncating. On Windows the source
        // handle denies writes to all aliases, including hard links.
        let mut options = OpenOptions::new();
        options
            .read(history)
            .write(true)
            .create(true)
            .truncate(false);
        let file = match options.open(path) {
            Ok(file) => file,
            #[cfg(windows)]
            Err(e) if input.is_some() && e.raw_os_error() == Some(32) => {
                out.stage(path.parent().unwrap_or(Path::new(".")))?;
                return Ok(out);
            }
            Err(e) => return Err(e),
        };
        #[cfg(unix)]
        if let Some(old) = input {
            use std::os::unix::fs::MetadataExt;
            let dest = file.metadata()?;
            if (old.dev(), old.ino()) == (dest.dev(), dest.ino()) {
                out.stage(path.parent().unwrap_or(Path::new(".")))?;
                return Ok(out);
            }
        }
        #[cfg(not(any(unix, windows)))]
        if input.is_some() {
            out.stage(&std::env::temp_dir())?;
            return Ok(out);
        }
        if regular_file(&file, path)?.is_some() {
            file.set_len(0)?;
        } else if history {
            // The open handle is a device, even though lookup by path
            // above could not identify it. Never seek on the device.
            drop(file);
            out.stage(&std::env::temp_dir())?;
            return Ok(out);
        }
        out.file = Some(file);
        Ok(out)
    }

    fn stage(&mut self, dir: &Path) -> io::Result<()> {
        let (file, staging) = scratch(dir)?;
        self.file = Some(file);
        self.staging = Some(staging);
        Ok(())
    }

    // Join per-block Adler-32s. The right block already includes a
    // starting 1, so only the left sum minus 1 contributes to its weight.
    fn update_checksum(&mut self) {
        if let Some((start, left)) = self.checksum {
            let data = &self.block[start..];
            let right = digest::<0>(data);
            const MOD: u64 = 65521;
            let adjustment = ((left & 65535) as u64 + MOD - 1) % MOD;
            let low = (adjustment + (right & 65535) as u64) % MOD;
            let high =
                ((left >> 16) as u64 + (right >> 16) as u64 + adjustment * data.len() as u64) % MOD;
            self.checksum = Some((0, ((high << 16) | low) as u32));
        }
    }

    fn flush_block(&mut self) -> io::Result<()> {
        self.update_checksum();
        if let Some(file) = self.file.as_mut() {
            file.write_all(&self.block)?;
            self.flushed += self.block.len();
            self.block.clear();
        }
        Ok(())
    }

    fn append<R: Read + Seek>(
        &mut self,
        src: &mut Source<R>,
        part: Part,
        path: &Path,
    ) -> io::Result<()> {
        let n = match part {
            Part::Literal(bytes) => bytes.len(),
            Part::Read(_, n) | Part::Back(_, n) | Part::Fill(_, n) | Part::Tile(_, n) => n,
        };
        let mut done = 0;
        while done < n {
            if self.block.len() == self.capacity {
                if self.file.is_none() {
                    // A checked update can stay entirely in memory up to this
                    // point. Prefer spare space beside a regular destination.
                    let regular = fs::metadata(path)
                        .map_or_else(|e| e.kind() == io::ErrorKind::NotFound, |m| m.is_file());
                    if !regular || self.stage(path.parent().unwrap_or(Path::new("."))).is_err() {
                        self.stage(&std::env::temp_dir())?;
                    }
                }
                self.flush_block()?;
            }
            let start = self.block.len();
            let count = (n - done).min(self.capacity - start);
            match part {
                Part::Literal(s) => self.block.extend_from_slice(&s[done..done + count]),
                Part::Fill(b, _) => self.block.resize(start + count, b),
                Part::Read(at, _) => {
                    self.block.resize(start + count, 0);
                    src.read((at + done) as u64, &mut self.block[start..])?;
                }
                Part::Back(distance, _) => {
                    self.copy_back(start, distance, count)?;
                }
                Part::Tile(seed, _) => {
                    let phase = done % seed.len();
                    let m = count.min(seed.len() - phase);
                    self.block.extend_from_slice(&seed[phase..phase + m]);
                    let k = (count - m).min(phase);
                    self.block.extend_from_slice(&seed[..k]);
                    repeat(&mut self.block, start, count);
                }
            }
            done += count;
        }
        Ok(())
    }

    // Fetch at most one period. A seed may straddle the on-disk prefix
    // and this block. Repeated bytes become available immediately.
    fn copy_back(&mut self, start: usize, distance: usize, count: usize) -> io::Result<()> {
        let seed = count.min(distance);
        self.block.resize(start + seed, 0);
        let (pos, disk) = schedule::history_span(self.flushed + start, start, distance, seed)
            .ok_or(io::ErrorKind::InvalidData)?;
        if disk != 0 {
            let file = self.file.as_mut().ok_or(io::ErrorKind::UnexpectedEof)?;
            file.seek(SeekFrom::Start(pos as u64))?;
            file.read_exact(&mut self.block[start..start + disk])?;
            file.seek(SeekFrom::Start(self.flushed as u64))?;
        }
        if disk < seed {
            let pos = start + disk - distance;
            self.block.copy_within(pos..pos + seed - disk, start + disk);
        }
        repeat(&mut self.block, start, count);
        Ok(())
    }

    fn finish(mut self, path: &Path) -> io::Result<()> {
        self.flush_block()?;
        if let Some(mut file) = self.file.take() {
            file.flush()?;
            if self.staging.is_some() {
                file.rewind()?;
                let mut dest = File::create(path)?;
                if io::copy(&mut file, &mut dest)? != self.flushed as u64 {
                    return Err(io::ErrorKind::UnexpectedEof.into());
                }
                dest.flush()?;
            }
            Ok(())
        } else {
            fs::write(path, self.block)
        }
    }
}

fn repeat(block: &mut Vec<u8>, start: usize, count: usize) {
    while block.len() < start + count {
        let n = (block.len() - start).min(start + count - block.len());
        block.extend_from_within(start..start + n);
    }
}

fn rebuild<R: Read + Seek>(
    file: R,
    length: u64,
    input: Option<&fs::Metadata>,
    patch: &[u8],
    output: &Path,
    limit: usize,
) -> Result<(), Failure> {
    let mut history = false;
    let total = walk::<DecodeError>(length, patch, limit, true, |event| {
        history |= matches!(event, Event::Emit(Part::Back(_, n)) if n>0);
        Ok(())
    })?;
    let mut src = Source {
        file,
        length,
        pages: vec![(u64::MAX, Vec::new()); SLOTS],
    };
    let mut out = match total {
        Some(total) => Output::new(output, total, history, input)?,
        None => {
            // A dependent window can refer to any earlier result, including
            // an unchecked prefix. Stage the whole stream, not just one window.
            Output::new(output, 0, true, None)?
        }
    };
    walk::<Failure>(length, patch, limit, false, |event| {
        match event {
            Event::Emit(part) => out.append(&mut src, part, output)?,
            Event::Start => out.checksum = Some((out.block.len(), 1)),
            Event::Verify(word) => {
                out.update_checksum();
                if out.checksum.take() != Some((0, word)) {
                    return Err(DecodeError::ChecksumMismatch.into());
                }
            }
        }
        Ok(())
    })?;
    drop(src);
    Ok(out.finish(output)?)
}

pub fn apply(old: &Path, patch: &Path, output: &Path, limit: usize) -> Result<(), Failure> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1); // FILE_SHARE_READ
    }
    let mut source = options.open(old)?;
    let meta = regular_file(&source, old)?;
    let mut patch_file = options.open(patch)?;
    if let Some(ref info) = meta {
        if let Some(pm) = regular_file(&patch_file, patch)? {
            if parallel::apply(&source, info.len(), &patch_file, pm.len(), output, limit)? {
                return Ok(());
            }
        }
    }
    let mut patch = Vec::new();
    patch_file.read_to_end(&mut patch)?;
    drop(patch_file);
    if let Some(meta) = meta {
        // Many short instructions are cheaper to execute directly on slices.
        // The guess only sizes scratch space. An underestimate is never a
        // decode error unless the caller's actual output limit was reached.
        const MAX: usize = 16 << 20;
        if meta.len() <= MAX as u64 && patch.len() >= PAGE.max(meta.len() as usize / 64) {
            let size = meta.len() as usize;
            let guess = size.saturating_add(patch.len()).min(MAX).min(limit);
            let mut original = vec![0; size];
            source.read_exact(&mut original)?;
            let mut result = vec![0; guess];
            match decode(&original, &patch, &mut result) {
                Ok(n) => {
                    drop(source);
                    return Ok(fs::write(output, &result[..n])?);
                }
                Err(DecodeError::OutputTooSmall) if guess < limit => source.rewind()?,
                Err(e) => return Err(e.into()),
            }
        }
        rebuild(source, meta.len(), Some(&meta), &patch, output, limit)
    } else {
        let mut data = Vec::new();
        source.read_to_end(&mut data)?;
        drop(source);
        let length = data.len() as u64;
        rebuild(Cursor::new(data), length, None, &patch, output, limit)
    }
}
