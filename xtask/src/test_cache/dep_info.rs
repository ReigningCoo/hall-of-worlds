//! Reading the `.d` file the compiler writes beside what it builds: every file
//! it read (sources, and what `include_str!` and the like took in) and every
//! environment variable `env!` asked for.

use std::path::{Component, Path, PathBuf};

/// What one `.d` file lists.
#[derive(Debug, PartialEq)]
pub(crate) struct DepInfo {
    /// The files read, from the workspace root, in order, each once.
    pub(crate) files: Vec<PathBuf>,
    /// The variables asked for, as `NAME=value` (`NAME` if it wasn't set).
    pub(crate) variables: Vec<String>,
}

/// Reads a `.d` file's text, or `None` if any of it isn't as expected or a
/// file is outside the workspace.
pub(crate) fn parse(text: &str, root: &Path) -> Option<DepInfo> {
    let (mut files, mut listed, mut variables) = (Vec::new(), None, Vec::new());
    for line in text.lines().map(str::trim_end) {
        if let Some(variable) = line.strip_prefix("# env-dep:") {
            variables.push(variable.to_owned());
        } else if line.starts_with('#') {
            return None;
        } else if let Some(file) = line.strip_suffix(':') {
            // Each file has a line of its own, with nothing after the colon.
            files.push(inside(root, &file.replace("\\ ", " "))?);
        } else if let Some((_, inputs)) = line.split_once(": ") {
            // What was built, then all it was built from: only counted, as
            // the lines above are simpler to read.
            let count = inputs.replace("\\ ", "").split_whitespace().count();
            if *listed.get_or_insert(count) != count {
                return None;
            }
        } else if !line.is_empty() {
            return None;
        }
    }
    if files.is_empty() || listed != Some(files.len()) {
        return None;
    }
    files.sort();
    files.dedup();
    variables.sort();
    Some(DepInfo { files, variables })
}

/// `path` (from the root, or whole) as a path from the root with no `..`.
pub(crate) fn inside(root: &Path, path: &str) -> Option<PathBuf> {
    let path = Path::new(path);
    let path = if path.is_absolute() {
        path.strip_prefix(root).ok()?
    } else {
        path
    };
    let mut plain = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Normal(name) => plain.push(name),
            Component::CurDir => {}
            // Past the root, there is nothing left to take away.
            Component::ParentDir => plain.pop().then_some(())?,
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(plain)
}

#[cfg(test)]
mod tests;
