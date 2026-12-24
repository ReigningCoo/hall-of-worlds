//! A test program's second key, made from what it is built from rather than
//! from the program: its sources' tokens (`tokens`), so that a comment, a
//! blank line or moved line numbers, which change the program, don't run its
//! tests again.
//!
//! It must have in it everything that decides the program and its results. So
//! whenever something is missing, can't be read or isn't as expected, there is
//! no key, and the program's own key decides.

use super::binaries::{Built, TestBinary};
use super::build_script;
use super::built::{Artifact, ScriptRun};
use super::compiled::{Compiled, Stamp};
use super::dep_info::{self, DepInfo};
use super::key::{hash_files, run_time_data};
use super::readers::{SOURCE_TESTS, SourceTests};
use super::snapshot::{Snapshot, hash_of};
use super::sources::Sources;
use super::surroundings::{self, add};
use super::workspace::Workspace;
use crate::target_dir::target_dir;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use web_delta::{hex, sha256};

/// Changed when how the key is made does, so older keys no longer count.
const VERSION: &str = "tokens 1";

/// The small crate `xtask` is itself built with, in the same way as for tests.
const USED_BY_XTASK: &str = "crates/web_delta";

/// The keys of one test program.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TokenKey {
    /// Of everything but the text of sources that tests read.
    pub(crate) all: String,
    /// Those tests, and the key with that text in it too.
    pub(crate) reading: Option<(String, &'static SourceTests)>,
}

/// What was built, and all that is worked out once for every program.
pub(crate) struct TokenKeys<'a> {
    pub(crate) root: &'a Path,
    pub(crate) before: Snapshot,
    /// When cargo finished: a file written since is someone else's build.
    pub(crate) built_by: SystemTime,
    pub(crate) artifacts: &'a [Artifact],
    pub(crate) scripts: &'a [ScriptRun],
    pub(crate) sources: Sources,
    pub(crate) compiled: Compiled,
    /// The same for every program; read the first time.
    pub(crate) shared: Option<Result<(Workspace, String), String>>,
}

impl<'a> TokenKeys<'a> {
    /// `before` is the sources as they were before `built` was.
    pub(crate) fn new(root: &'a Path, built: &'a Built, before: Snapshot) -> Self {
        Self {
            root,
            before,
            built_by: built.by,
            artifacts: &built.artifacts,
            scripts: &built.scripts,
            sources: Sources::default(),
            compiled: Compiled::load(&target_dir(root)),
            shared: None,
        }
    }

    /// Notes what everything just compiled was compiled from. All of it, even
    /// for programs that will be skipped, as it can't be told later.
    pub(crate) fn note_compiled(&mut self) {
        for built in self.artifacts.iter().filter(|built| !built.fresh) {
            if let Some((stamp, from)) = self.compiled_from(built) {
                self.compiled.note(&built.file, stamp, &from);
            }
        }
        self.compiled.save();
    }

    /// The first source files of small things that were already built, by a
    /// command that didn't note their sources. `cargo xtask` always does that
    /// to `web_delta`, by building itself first, and build scripts are hardly
    /// ever compiled again, so waiting for the next time wouldn't do.
    pub(crate) fn to_build_again(&self) -> Vec<PathBuf> {
        let small = |built: &&Artifact| {
            built.is_build_script || built.package_dir == self.root.join(USED_BY_XTASK)
        };
        let unknown = |built: &&Artifact| {
            built.fresh
                && !built.is_tests
                && self
                    .compiled_from(built)
                    .is_some_and(|(stamp, from)| !self.compiled.is_from(&built.file, stamp, &from))
        };
        let again = self.artifacts.iter().filter(small).filter(unknown);
        again.map(|built| built.source.clone()).collect()
    }

    /// A built file's stamp and the hash of the sources it lists, if they are
    /// as they were before the build.
    fn compiled_from(&self, built: &Artifact) -> Option<(Stamp, String)> {
        let (stamp, info) = self.listed(built).ok()?;
        let files = info.files.iter().map(|file| {
            let now = hash_of(&self.root.join(file))?;
            (self.before.hash(file) == Some(now.as_str())).then_some((file, now))
        });
        let files = files.collect::<Option<Vec<_>>>()?;
        let from = hash_list(files.iter().map(|(file, raw)| (*file, raw.as_str())));
        Some((stamp, from))
    }

    /// Whether this build compiled anything.
    pub(crate) fn any_compiled(&self) -> bool {
        self.artifacts.iter().any(|built| !built.fresh)
    }

    /// The program's keys, or why it has none.
    pub(crate) fn of(&mut self, binary: &TestBinary) -> Result<TokenKey, String> {
        let root = self.root;
        let (package, data) = run_time_data(root, binary).ok_or("its crate isn't listed")?;
        let shared = self
            .shared
            .get_or_insert_with(|| Ok((Workspace::read(root)?, surroundings::describe(root)?)));
        let (workspace, surroundings) = shared.as_ref().map_err(Clone::clone)?;
        let mut text = format!("{VERSION}\n{surroundings}");
        let folders = workspace.built_from(&binary.package_dir);
        let folders = folders.ok_or("cargo doesn't list its crate")?;

        for folder in &folders {
            let manifest = folder.join("Cargo.toml");
            let hash = hash_of(&manifest).ok_or("a Cargo.toml can't be read")?;
            add(&mut text, &manifest.display().to_string(), &hash);
        }
        let reader = SOURCE_TESTS.iter().find(|tests| tests.package == package);
        let used = |built: &&Artifact| {
            built.file == binary.path
                || !built.is_tests && !built.is_program && folders.contains(&built.package_dir)
        };
        let mut built: Vec<&Artifact> = self.artifacts.iter().filter(used).collect();
        built.sort_by(|a, b| a.file.cmp(&b.file));
        let libraries = built
            .iter()
            .filter(|built| !built.is_tests && !built.is_build_script);
        if folders.iter().any(|folder| {
            *folder != binary.package_dir
                && !libraries.clone().any(|built| built.package_dir == *folder)
        }) || !built.iter().any(|built| built.is_tests)
        {
            return Err("cargo didn't list all it is built from".into());
        }
        let built_scripts: Vec<&Path> = built
            .iter()
            .filter(|built| built.is_build_script)
            .map(|built| built.package_dir.as_path())
            .collect();
        for built in built {
            self.add_artifact(built, reader, &mut text)?;
        }
        build_script::add_all(self.scripts, &built_scripts, &mut text)?;

        // The sources that tests read are left to the second key.
        let data = data
            .iter()
            .filter(|path| reader.is_none_or(|reader| reader.reads != **path));
        text.push_str(&hash_files(root, data.copied()));
        let all = hex(&sha256(text.as_bytes()));
        let reading = reader.map(|reader| {
            let read = hash_files(root, [reader.reads].into_iter());
            (hex(&sha256(format!("{all}\n{read}").as_bytes())), reader)
        });
        Ok(TokenKey { all, reading })
    }

    /// Whether the program is still the one that was built.
    pub(crate) fn is_as_built(&self, binary: &TestBinary) -> bool {
        Stamp::of(&binary.path).is_some_and(|stamp| stamp.is_by(self.built_by))
    }

    /// Adds one built file: how it was built and all it was built from.
    fn add_artifact(
        &mut self,
        built: &Artifact,
        reader: Option<&SourceTests>,
        text: &mut String,
    ) -> Result<(), String> {
        let (stamp, info) = self.listed(built)?;
        self.sources.read(self.root, &info.files);
        add(text, &built.file.display().to_string(), &built.how);
        add(text, "variables", &info.variables.join("\n"));
        let mut raw = Vec::new();
        for file in &info.files {
            let source = self.sources.unchanged(file, &self.before)?;
            let name = file.to_string_lossy().replace('\\', "/");
            if let Some(why) = &source.reads {
                let is_listed = reader.is_some_and(|reader| reader.file == name);
                if !is_listed || source.shared {
                    return Err(format!("{name} has {why}, so may depend on sources' text"));
                }
            }
            add(text, &name, &source.tokens);
            raw.push((file, source.raw.as_str()));
        }
        let from = hash_list(raw.into_iter());
        if !self.compiled.is_from(&built.file, stamp, &from) {
            let name = built.package_dir.file_name().unwrap_or_default();
            let name = name.to_string_lossy();
            return Err(format!(
                "something else built {name}, so from which sources isn't known \
                 (`cargo clean -p {name}` puts that right)"
            ));
        }
        Ok(())
    }

    /// A built file's stamp and what its `.d` file lists.
    fn listed(&self, built: &Artifact) -> Result<(Stamp, DepInfo), String> {
        let path = built.dep_info().ok_or("a built file has no name")?;
        let stamp = Stamp::of(&built.file).ok_or("a built file can't be read")?;
        let list = Stamp::of(&path).ok_or_else(|| format!("{} is missing", path.display()))?;
        if !stamp.is_by(self.built_by) || !list.is_by(self.built_by) {
            return Err("it was built again since".into());
        }
        let info = fs::read_to_string(&path).ok();
        let info = info.and_then(|text| dep_info::parse(&text, self.root));
        let info = info.ok_or_else(|| format!("{} isn't as expected", path.display()))?;
        Ok((stamp, info))
    }
}

/// One hash of many files' names and hashes.
fn hash_list<'a>(files: impl Iterator<Item = (&'a PathBuf, &'a str)>) -> String {
    let lines = files.map(|(file, hash)| format!("{} {hash}\n", file.display()));
    hex(&sha256(lines.collect::<String>().as_bytes()))
}
