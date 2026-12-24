//! The token key of a pretend server crate, which uses a pretend shared one.

use super::binaries::TestBinary;
use super::built::Artifact;
use super::compiled::Compiled;
use super::snapshot::Snapshot;
use super::sources::Sources;
use super::token_key::{TokenKey, TokenKeys};
use super::workspace::Workspace;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const SHARED: &str = "/// One.\npub const ONE: u32 = 1;\n";
const READER: &str = "#[test]\nfn reads() { let a = Path::new(\"../src\"); }\n";

struct Project {
    root: PathBuf,
    artifacts: Vec<Artifact>,
    surroundings: String,
}

impl Project {
    fn new(test: &str) -> Self {
        let id = std::process::id();
        let root = std::env::temp_dir().join(format!("xtask-token-key-{test}-{id}"));
        let _ = fs::remove_dir_all(&root);
        let project = Self {
            artifacts: vec![
                artifact(&root, "shared", "libshared-1.rlib", false),
                artifact(&root, "server", "server-1.exe", true),
            ],
            root,
            surroundings: "compiler 1".into(),
        };
        project.write("crates/shared/Cargo.toml", "[package]");
        project.write("crates/server/Cargo.toml", "[package]");
        project.write("crates/shared/src/lib.rs", SHARED);
        project.write("crates/shared/src/data.ron", "(1)");
        project.write("crates/server/src/lib.rs", "mod environment;\n");
        project.write("crates/server/src/unused.rs", "// Not in the program.\n");
        project.write("crates/server/src/environment/tests.rs", READER);
        project.write("dev_areas/inn.ron", "(2)");
        project.build();
        project
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    /// Writes what the compiler would.
    fn build(&self) {
        self.write("target/libshared-1.rlib", "library");
        self.write("target/server-1.exe", "program");
        self.list("shared", &["shared/src/lib.rs", "shared/src/data.ron"], "");
        let files = ["server/src/lib.rs", "server/src/environment/tests.rs"];
        self.list("server", &files, "# env-dep:CARGO_PKG_VERSION=1\n");
    }

    fn list(&self, name: &str, files: &[&str], variables: &str) {
        let files: Vec<_> = files.iter().map(|file| format!("crates/{file}")).collect();
        let lines = files.join(":\n");
        let text = format!("a.d: {}\n\n{lines}:\n\n{variables}", files.join(" "));
        self.write(&format!("target/{name}-1.d"), &text);
    }

    fn keys(&self, before: Snapshot) -> TokenKeys<'_> {
        let folder = |name: &str| self.root.join("crates").join(name);
        let package = |name: &str, uses: &str| {
            let manifest = folder(name).join("Cargo.toml");
            serde_json::json!({"source": null, "manifest_path": manifest,
                "dependencies": [{"path": folder(uses)}]})
        };
        let metadata = serde_json::json!({"resolve": {"nodes": []},
            "packages": [package("server", "shared"), package("shared", "shared")]});
        let workspace = Workspace::parse(&metadata.to_string(), &self.root).unwrap();
        TokenKeys {
            root: &self.root,
            before,
            built_by: SystemTime::now() + Duration::from_secs(1),
            artifacts: &self.artifacts,
            scripts: &[],
            sources: Sources::default(),
            compiled: Compiled::load(&self.root.join("target")),
            shared: Some(Ok((workspace, self.surroundings.clone()))),
        }
    }

    /// The key after building everything as it is now.
    fn key(&self) -> Result<TokenKey, String> {
        let mut keys = self.keys(Snapshot::take(&self.root));
        keys.note_compiled();
        keys.of(&self.binary())
    }

    fn binary(&self) -> TestBinary {
        TestBinary {
            path: self.root.join("target/server-1.exe"),
            package_dir: self.root.join("crates/server"),
        }
    }
}

fn artifact(root: &Path, package: &str, file: &str, is_tests: bool) -> Artifact {
    Artifact {
        package_dir: root.join("crates").join(package),
        file: root.join("target").join(file),
        source: root.join("crates").join(package).join("src/lib.rs"),
        is_tests,
        is_program: false,
        is_build_script: false,
        fresh: false,
        how: "[] profile".into(),
    }
}

#[test]
fn comments_and_blank_lines_keep_the_key() {
    let project = Project::new("comments");
    let before = project.key().unwrap();
    project.write("target/server-1.exe", "a program with moved line numbers");
    let changed = format!("// New.\n\n{}", SHARED.replace("One.", "Two."));
    project.write("crates/shared/src/lib.rs", &changed);
    assert_eq!(project.key().unwrap(), before);
}

#[test]
fn everything_the_program_is_made_from_changes_the_key() {
    type Change = fn(&mut Project);
    let changes: [(&str, Change); 13] = [
        ("a number", |project| {
            project.write("crates/shared/src/lib.rs", &SHARED.replace("= 1", "= 2"));
        }),
        ("an included file", |project| {
            project.write("crates/shared/src/data.ron", "(2)");
        }),
        ("a comment in an included file", |project| {
            project.write("crates/shared/src/data.ron", "(1) // One.");
        }),
        ("the crate's own source", |project| {
            project.write("crates/server/src/lib.rs", "mod environment; mod a;\n");
        }),
        ("a file more", |project| {
            project.write("crates/shared/src/more.rs", "");
            let files = [
                "shared/src/lib.rs",
                "shared/src/data.ron",
                "shared/src/more.rs",
            ];
            project.list("shared", &files, "");
        }),
        ("a file less", |project| {
            project.list("shared", &["shared/src/lib.rs"], "");
        }),
        ("a variable", |project| {
            let files = ["server/src/lib.rs", "server/src/environment/tests.rs"];
            project.list("server", &files, "# env-dep:CARGO_PKG_VERSION=2\n");
        }),
        ("a manifest", |project| {
            project.write("crates/server/Cargo.toml", "[package] # new");
        }),
        ("the manifest of a crate it uses", |project| {
            project.write("crates/shared/Cargo.toml", "[package] # new");
        }),
        ("a file its tests read", |project| {
            project.write("dev_areas/inn.ron", "(3)");
        }),
        ("a new file its tests read", |project| {
            project.write("dev_areas/new.ron", "(3)");
        }),
        ("features or profile", |project| {
            project.artifacts[0].how = "[\"debug-api\"] profile".into();
        }),
        (
            "the compiler, versions, settings or environment",
            |project| {
                project.surroundings = "compiler 2".into();
            },
        ),
    ];
    let mut project = Project::new("changes");
    let before = project.key().unwrap();
    for (what, change) in changes {
        change(&mut project);
        let after = project.key().unwrap();
        assert_ne!(after.all, before.all, "{what}");
        assert_ne!(after.reading, before.reading, "{what}");
        project = Project::new("changes");
        assert_eq!(project.key().unwrap(), before, "back as it was");
    }
}

#[test]
fn the_text_of_sources_changes_only_the_key_of_tests_reading_it() {
    let project = Project::new("reading");
    let before = project.key().unwrap();
    project.write("crates/server/src/unused.rs", "// HOW_NEW\n");
    let after = project.key().unwrap();
    assert_eq!(after.all, before.all);
    let reading = |key: &TokenKey| key.reading.clone().unwrap().0;
    assert_ne!(reading(&after), reading(&before));
}

#[test]
fn anything_missing_or_unsure_means_no_key() {
    type Change = fn(&mut Project);
    let changes: [(&str, Change); 9] = [
        ("a source that isn't Rust", |project| {
            project.write("crates/shared/src/lib.rs", "fn {");
        }),
        ("a source gone", |project| {
            fs::remove_file(project.root.join("crates/shared/src/lib.rs")).unwrap();
        }),
        ("no list of files", |project| {
            fs::remove_file(project.root.join("target/shared-1.d")).unwrap();
        }),
        ("a list that isn't one", |project| {
            project.write("target/shared-1.d", "a");
        }),
        ("a file from elsewhere", |project| {
            project.write("made/a.rs", "");
            project.list("shared", &["../made/a.rs"], "");
        }),
        ("a library cargo didn't list", |project| {
            project.artifacts.remove(0);
        }),
        ("a new reader of sources", |project| {
            let reads = "fn a() { b(\"../shared/src\"); }";
            project.write("crates/server/src/lib.rs", reads);
        }),
        ("a reader that others can use", |project| {
            let shared = READER.replace("fn", "pub fn");
            project.write("crates/server/src/environment/tests.rs", &shared);
        }),
        ("a build script that said nothing", |project| {
            let mut script = project.artifacts[0].clone();
            script.is_build_script = true;
            project.artifacts.push(script);
        }),
    ];
    for (what, change) in changes {
        let mut project = Project::new("unsure");
        change(&mut project);
        assert!(project.key().is_err(), "{what}");
    }
}

#[test]
fn a_program_not_built_from_these_sources_has_no_key() {
    let mut project = Project::new("stale");
    let before = project.key().unwrap();
    for built in &mut project.artifacts {
        built.fresh = true;
    }
    assert_eq!(project.key().unwrap(), before, "used again, as noted");

    // Cargo took the old library as up to date.
    let changed = SHARED.replace("= 1", "= 2");
    project.write("crates/shared/src/lib.rs", &changed);
    assert!(project.key().is_err(), "a source it wasn't compiled from");
    project.write("crates/shared/src/lib.rs", SHARED);
    assert_eq!(project.key().unwrap(), before);
    project.write("target/libshared-1.rlib", "built by another command");
    assert!(project.key().is_err(), "built when nobody noted it");
}

#[test]
fn only_small_things_of_unknown_sources_are_built_again() {
    let mut project = Project::new("again");
    let again = |project: &Project| {
        let mut keys = project.keys(Snapshot::take(&project.root));
        keys.note_compiled();
        keys.to_build_again()
    };
    project.artifacts[0].fresh = true;
    assert!(again(&project).is_empty(), "a large crate");
    project.artifacts[0].is_build_script = true;
    let source = project.artifacts[0].source.clone();
    assert_eq!(again(&project), [source]);
    project.artifacts[0].fresh = false;
    assert!(again(&project).is_empty(), "just compiled");
    project.artifacts[0].fresh = true;
    assert!(again(&project).is_empty(), "noted");
}

#[test]
fn a_change_during_the_build_means_no_key() {
    let project = Project::new("during");
    let before = Snapshot::take(&project.root);
    project.write("crates/shared/src/lib.rs", &SHARED.replace("= 1", "= 2"));
    let mut keys = project.keys(before);
    keys.note_compiled();
    assert!(keys.of(&project.binary()).is_err(), "a source");

    let mut keys = project.keys(Snapshot::take(&project.root));
    keys.built_by = SystemTime::now() - Duration::from_secs(60);
    keys.note_compiled();
    assert!(keys.of(&project.binary()).is_err(), "built again since");
    assert!(!keys.is_as_built(&project.binary()));
}
