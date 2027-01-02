// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Files and folders in memory, each with what it holds now and what a power cut leaves of it.

use crate::{Kind, Left};
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};

/// A file or folder has the number of its place in `nodes`, which stays the same when it gets another name.
#[derive(Clone)]
pub(crate) struct Tree {
    nodes: Vec<Node>,
}

#[derive(Clone)]
enum Node {
    File { now: Vec<u8>, kept: Vec<u8> },
    Folder { now: BTreeMap<String, usize>, kept: BTreeMap<String, usize> },
}

const ROOT: usize = 0;

/// The names of a path. `.` and `..` are among them, since what stands before has to be a folder.
fn names(path: &str) -> io::Result<Vec<&str>> {
    if path.is_empty() {
        return Err(ErrorKind::NotFound.into());
    }
    Ok(path.split('/').filter(|it| !it.is_empty()).collect())
}

fn new_folder() -> Node {
    Node::Folder { now: BTreeMap::new(), kept: BTreeMap::new() }
}

impl Tree {
    pub(crate) fn new() -> Tree {
        Tree { nodes: vec![new_folder()] }
    }

    fn inside(&self, folder: usize) -> io::Result<&BTreeMap<String, usize>> {
        match &self.nodes[folder] {
            Node::Folder { now, .. } => Ok(now),
            Node::File { .. } => Err(ErrorKind::NotADirectory.into()),
        }
    }

    fn inside_mut(&mut self, folder: usize) -> io::Result<&mut BTreeMap<String, usize>> {
        match &mut self.nodes[folder] {
            Node::Folder { now, .. } => Ok(now),
            Node::File { .. } => Err(ErrorKind::NotADirectory.into()),
        }
    }

    fn walk(&self, names: &[&str]) -> io::Result<usize> {
        Ok(self.way(names)?.last().copied().unwrap_or(ROOT))
    }

    /// What stands between the root and where `names` leads, with both. Above the root is the root.
    fn way(&self, names: &[&str]) -> io::Result<Vec<usize>> {
        let mut way = vec![ROOT];
        for name in names {
            let inside = self.inside(way.last().copied().unwrap_or(ROOT))?;
            match *name {
                "." => {}
                ".." if way.len() > 1 => drop(way.pop()),
                ".." => {}
                _ => way.push(*inside.get(*name).ok_or(ErrorKind::NotFound)?),
            }
        }
        Ok(way)
    }

    /// The folder that a path is in, the name of it there, and what has that name. The root has none, and neither has a
    /// path that ends in `.` or `..`.
    fn place<'p>(&self, path: &'p str) -> io::Result<Option<(usize, &'p str, Option<usize>)>> {
        let names = names(path)?;
        let Some((name, folders)) = names.split_last() else { return Ok(None) };
        let folder = self.walk(folders)?;
        if matches!(*name, "." | "..") {
            return self.walk(&names).map(|_| None);
        }
        Ok(Some((folder, name, self.inside(folder)?.get(*name).copied())))
    }

    pub(crate) fn kind(&self, path: &str) -> Option<Kind> {
        match self.nodes[self.walk(&names(path).ok()?).ok()?] {
            Node::File { .. } => Some(Kind::File),
            Node::Folder { .. } => Some(Kind::Folder),
        }
    }

    pub(crate) fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        match &self.nodes[self.walk(&names(path)?)?] {
            Node::File { now, .. } => Ok(now.clone()),
            Node::Folder { .. } => Err(ErrorKind::IsADirectory.into()),
        }
    }

    /// The bytes of the file at `path`, which is made if there is none.
    pub(crate) fn open(&mut self, path: &str) -> io::Result<&mut Vec<u8>> {
        let Some((folder, name, old)) = self.place(path)? else { return Err(ErrorKind::IsADirectory.into()) };
        let node = match old {
            Some(node) => node,
            None => {
                self.nodes.push(Node::File { now: Vec::new(), kept: Vec::new() });
                let node = self.nodes.len() - 1;
                self.inside_mut(folder)?.insert(name.to_string(), node);
                node
            }
        };
        match &mut self.nodes[node] {
            Node::File { now, .. } => Ok(now),
            Node::Folder { .. } => Err(ErrorKind::IsADirectory.into()),
        }
    }

    pub(crate) fn sync(&mut self, path: &str) -> io::Result<()> {
        let node = self.walk(&names(path)?)?;
        match &mut self.nodes[node] {
            Node::File { now, kept } => *kept = now.clone(),
            Node::Folder { now, kept } => *kept = now.clone(),
        }
        Ok(())
    }

    pub(crate) fn sync_all(&mut self) {
        for node in &mut self.nodes {
            match node {
                Node::File { now, kept } => *kept = now.clone(),
                Node::Folder { now, kept } => *kept = now.clone(),
            }
        }
    }

    fn is_folder(&self, node: usize) -> bool {
        matches!(self.nodes[node], Node::Folder { .. })
    }

    /// Fails unless the folder `node` has nothing in it.
    fn has_nothing(&self, node: usize) -> io::Result<()> {
        if self.inside(node)?.is_empty() { Ok(()) } else { Err(ErrorKind::DirectoryNotEmpty.into()) }
    }

    pub(crate) fn rename(&mut self, from: &str, to: &str) -> io::Result<()> {
        // The root is in use, as Linux says.
        let (Some((old_folder, old_name, moved)), Some((folder, name, there))) = (self.place(from)?, self.place(to)?)
        else {
            return Err(ErrorKind::ResourceBusy.into());
        };
        let moved = moved.ok_or(ErrorKind::NotFound)?;
        if there == Some(moved) {
            return Ok(());
        }
        // A folder can't go into itself, or into the place of one that it is in.
        let (from, to) = (names(from)?, names(to)?);
        if self.way(&to[..to.len() - 1])?.contains(&moved) {
            return Err(ErrorKind::InvalidInput.into());
        }
        if let Some(there) = there {
            if self.way(&from[..from.len() - 1])?.contains(&there) {
                return Err(ErrorKind::DirectoryNotEmpty.into());
            }
            match (self.is_folder(moved), self.is_folder(there)) {
                (true, true) => self.has_nothing(there)?,
                (true, false) => return Err(ErrorKind::NotADirectory.into()),
                (false, true) => return Err(ErrorKind::IsADirectory.into()),
                (false, false) => {}
            }
        }
        self.inside_mut(old_folder)?.remove(old_name);
        self.inside_mut(folder)?.insert(name.to_string(), moved);
        Ok(())
    }

    pub(crate) fn remove(&mut self, path: &str) -> io::Result<()> {
        let Some((folder, name, node)) = self.place(path)? else { return Err(ErrorKind::IsADirectory.into()) };
        if self.is_folder(node.ok_or(ErrorKind::NotFound)?) {
            return Err(ErrorKind::IsADirectory.into());
        }
        self.inside_mut(folder)?.remove(name);
        Ok(())
    }

    pub(crate) fn make_folder(&mut self, path: &str) -> io::Result<()> {
        let Some((folder, name, None)) = self.place(path)? else { return Err(ErrorKind::AlreadyExists.into()) };
        self.nodes.push(new_folder());
        let node = self.nodes.len() - 1;
        self.inside_mut(folder)?.insert(name.to_string(), node);
        Ok(())
    }

    pub(crate) fn remove_folder(&mut self, path: &str) -> io::Result<()> {
        let Some((folder, name, node)) = self.place(path)? else { return Err(ErrorKind::ResourceBusy.into()) };
        self.has_nothing(node.ok_or(ErrorKind::NotFound)?)?;
        self.inside_mut(folder)?.remove(name);
        Ok(())
    }

    pub(crate) fn list(&self, path: &str) -> io::Result<Vec<String>> {
        Ok(self.inside(self.walk(&names(path)?)?)?.keys().cloned().collect())
    }

    /// The paths of all files, in the order of their bytes in each folder.
    pub(crate) fn files(&self) -> Vec<String> {
        let mut files = Vec::new();
        let mut open = vec![(String::new(), ROOT)];
        while let Some((path, node)) = open.pop() {
            match &self.nodes[node] {
                Node::File { .. } => files.push(path),
                Node::Folder { now, .. } => {
                    for (name, node) in now.iter().rev() {
                        open.push((if path.is_empty() { name.clone() } else { format!("{path}/{name}") }, *node));
                    }
                }
            }
        }
        files
    }

    /// The power goes, and comes back.
    pub(crate) fn lose(&mut self, left: Left) {
        for node in &mut self.nodes {
            match node {
                Node::File { now, kept } => {
                    match left {
                        Left::Synced | Left::Names => *now = kept.clone(),
                        Left::HalfOfTheBytes | Left::NamesAndHalfOfTheBytes => {
                            let same = now.iter().zip(kept.iter()).take_while(|(a, b)| a == b).count();
                            now.truncate(same + (now.len() - same) / 2);
                        }
                        Left::Bytes | Left::All => {}
                    }
                    *kept = now.clone();
                }
                Node::Folder { now, kept } => {
                    if matches!(left, Left::Synced | Left::Bytes | Left::HalfOfTheBytes) {
                        *now = kept.clone();
                    }
                    *kept = now.clone();
                }
            }
        }
    }
}
