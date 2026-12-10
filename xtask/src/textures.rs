//! `cargo xtask textures`: Poly Haven's textures the game draws surfaces with.
//!
//! `xtask/textures.ron` lists each Poly Haven texture (by its id) with the size
//! it ships at and, if wanted, a colour to tint it by and a name of its own.
//! For each, the 1k JPEG Diffuse, normal (OpenGL) and ambient occlusion maps
//! are downloaded once from polyhaven.com into `polyhaven/` in cargo's target
//! folder, the occlusion is multiplied into the colours, and both are shrunk to
//! the size given, into `crates/client/assets/textures/<name>.jpg` and
//! `<name>_n.jpg`. Pictures no longer listed are removed, and the credits
//! (`ATTRIBUTION.md` and `docs/credits.md`) are given every author named on a
//! listed texture. `check` (part of `lint`) fails when the list and the
//! pictures differ.

mod credits;
mod fetch;
mod process;

use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

const LIST: &str = "xtask/textures.ron";
const OUT: &str = "crates/client/assets/textures";

/// One texture in the list.
#[derive(Deserialize, Debug)]
struct Entry {
    /// Poly Haven's id, as in its address.
    id: String,
    /// The file name it ships as, if not its id (a tinted copy).
    #[serde(default)]
    name: Option<String>,
    /// Pixels across (and down) it ships at.
    size: u32,
    /// Red, green and blue to multiply its colours by.
    #[serde(default)]
    tint: Option<(f32, f32, f32)>,
}

impl Entry {
    fn name(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.id)
    }
}

/// Makes every listed texture, removes the rest and writes the credits.
pub fn make(root: &Path) -> ExitCode {
    println!("==> Textures: {LIST} into {OUT}");
    match make_all(root) {
        Ok(count) => {
            println!("==> {count} textures made");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("==> FAILED: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Fails if a texture is listed without its pictures, or a picture isn't
/// listed.
pub fn check(root: &Path) -> ExitCode {
    println!("==> Textures");
    let result = listed(root).and_then(|entries| {
        let wanted: BTreeSet<String> = entries.iter().flat_map(|e| file_names(e.name())).collect();
        let made = made(root)?;
        let missing: Vec<_> = wanted.difference(&made).collect();
        let unlisted: Vec<_> = made.difference(&wanted).collect();
        if missing.is_empty() && unlisted.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "missing {missing:?}, not listed {unlisted:?}: run `cargo xtask textures`"
            ))
        }
    });
    match result {
        Ok(()) => {
            println!("==> Every listed texture is made");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("==> FAILED: {error}");
            ExitCode::FAILURE
        }
    }
}

fn make_all(root: &Path) -> Result<usize, String> {
    let entries = listed(root)?;
    let cache = crate::target_dir::target_dir(root).join("polyhaven");
    let out = root.join(OUT);
    fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut authors = BTreeSet::new();
    let mut wanted = BTreeSet::new();
    for entry in &entries {
        let maps = fetch::maps(&cache, &entry.id)?;
        authors.extend(maps.authors.iter().cloned());
        process::write(entry, &maps, &out)?;
        wanted.extend(file_names(entry.name()));
        println!("    {}", entry.name());
    }
    for old in made(root)?.difference(&wanted) {
        let path = out.join(old);
        fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("    removed {old}");
    }
    credits::write(root, &authors)?;
    Ok(entries.len())
}

/// A texture's two files.
fn file_names(name: &str) -> [String; 2] {
    [format!("{name}.jpg"), format!("{name}_n.jpg")]
}

fn listed(root: &Path) -> Result<Vec<Entry>, String> {
    let path = root.join(LIST);
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    ron::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The pictures in the textures folder now.
fn made(root: &Path) -> Result<BTreeSet<String>, String> {
    let out = root.join(OUT);
    let Ok(read) = fs::read_dir(&out) else {
        return Ok(BTreeSet::new());
    };
    let mut names = BTreeSet::new();
    for file in read {
        let file = file.map_err(|e| format!("{}: {e}", out.display()))?;
        let name = file.file_name().to_string_lossy().into_owned();
        if name.ends_with(".jpg") {
            names.insert(name);
        }
    }
    Ok(names)
}
