//! `cargo xtask textures`: Poly Haven's textures the game draws surfaces with.
//!
//! `xtask/textures.ron` lists each Poly Haven texture (by its id) with the size
//! it ships at and, if wanted, a colour to tint it by and a name of its own.
//! For each, the 1k JPEG Diffuse, normal (OpenGL) and ambient occlusion maps
//! are downloaded once from polyhaven.com into `polyhaven/` in cargo's target
//! folder, the occlusion is multiplied into the colours, and both are shrunk to
//! the size given, into `crates/client/assets/textures/<name>.jpg` and
//! `<name>_n.jpg`, or, for those listed with an `atlas`, put together in order
//! into `<atlas>.jpg` and `<atlas>_n.jpg` (`atlas`). Pictures no longer listed are removed, and the credits
//! (`ATTRIBUTION.md` and `docs/credits.md`) are given every author named on a
//! listed texture. `check` (part of `lint`) fails when the list and the
//! pictures differ.

mod atlas;
mod credits;
mod end_grain;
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
    /// Made grey, its average lightness the same as every grey one's, for
    /// the client to tint (furniture's woods and stones).
    #[serde(default)]
    grey: bool,
    /// Turned a quarter clockwise (a wood's grain running across the picture,
    /// furniture's runs down it).
    #[serde(default)]
    turn: bool,
    /// The atlas it is a tile of, instead of pictures of its own.
    #[serde(default)]
    atlas: Option<String>,
    /// Drawn here rather than downloaded: `end_grain` (`id`), wood's end.
    #[serde(default)]
    drawn: bool,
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
        let wanted = wanted_files(&entries);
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
    // Each atlas's tiles, in the order listed, and the size of its first.
    let mut atlases: Vec<(&str, u32, Vec<_>)> = Vec::new();
    for entry in &entries {
        let pictures = if entry.drawn {
            match entry.id.as_str() {
                "end_grain" => end_grain::draw(entry.size),
                other => return Err(format!("nothing draws `{other}`")),
            }
        } else {
            let maps = fetch::maps(&cache, &entry.id)?;
            authors.extend(maps.authors.iter().cloned());
            process::pictures(entry, &maps)?
        };
        match &entry.atlas {
            None => process::save_pair(entry.name(), &pictures.0, &pictures.1, &out)?,
            Some(atlas) => match atlases.iter_mut().find(|(name, ..)| name == atlas) {
                Some((.., size, tiles)) if *size == entry.size => tiles.push(pictures),
                Some(_) => return Err(format!("{}: not the size of {atlas}'s tiles", entry.id)),
                None => atlases.push((atlas, entry.size, vec![pictures])),
            },
        }
        println!("    {}", entry.name());
    }
    for (name, size, tiles) in &atlases {
        let (colour, normal) = atlas::build(tiles, *size);
        process::save_pair(name, &colour, &normal, &out)?;
        println!("    {name}: {} tiles", tiles.len());
    }
    let wanted = wanted_files(&entries);
    for old in made(root)?.difference(&wanted) {
        let path = out.join(old);
        fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("    removed {old}");
    }
    credits::write(root, &authors)?;
    Ok(entries.len())
}

/// The files the list makes: each texture's own, and each atlas's.
fn wanted_files(entries: &[Entry]) -> BTreeSet<String> {
    entries
        .iter()
        .flat_map(|entry| file_names(entry.atlas.as_deref().unwrap_or(entry.name())))
        .collect()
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
