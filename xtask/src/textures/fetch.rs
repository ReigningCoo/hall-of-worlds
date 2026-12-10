//! Downloading a texture's maps and authors from Poly Haven, once: everything
//! is kept in the cache folder and read from there next time.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Poly Haven asks programs using its API to name themselves.
const USER_AGENT: &str = "hall-of-worlds-xtask";
const API: &str = "https://api.polyhaven.com";

/// A texture's maps on disk, and who made it.
pub struct Maps {
    pub diffuse: PathBuf,
    pub normal: PathBuf,
    /// Not every texture has one.
    pub occlusion: Option<PathBuf>,
    pub authors: Vec<String>,
}

/// Downloads (unless already kept) `id`'s 1k JPEG maps and its authors.
pub fn maps(cache: &Path, id: &str) -> Result<Maps, String> {
    let folder = cache.join(id);
    fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let files = json(&folder.join("files.json"), &format!("{API}/files/{id}"))?;
    let info = json(&folder.join("info.json"), &format!("{API}/info/{id}"))?;
    let url = |map: &str| files[map]["1k"]["jpg"]["url"].as_str().map(str::to_owned);
    let get = |map: &str, file: &str| -> Result<Option<PathBuf>, String> {
        let Some(url) = url(map) else {
            return Ok(None);
        };
        let path = folder.join(file);
        download(&path, &url)?;
        Ok(Some(path))
    };
    let diffuse = get("Diffuse", "diffuse.jpg")?.ok_or(format!("{id} has no Diffuse map"))?;
    let normal = get("nor_gl", "normal.jpg")?.ok_or(format!("{id} has no nor_gl map"))?;
    let occlusion = get("AO", "occlusion.jpg")?;
    let authors = info["authors"]
        .as_object()
        .map(|authors| authors.keys().cloned().collect())
        .unwrap_or_default();
    Ok(Maps {
        diffuse,
        normal,
        occlusion,
        authors,
    })
}

/// A JSON answer from the API, kept at `path`.
fn json(path: &Path, url: &str) -> Result<serde_json::Value, String> {
    download(path, url)?;
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Downloads `url` to `path` with curl, unless it is already there. Written
/// beside it first, so a broken download is never kept.
fn download(path: &Path, url: &str) -> Result<(), String> {
    if path.exists() {
        return Ok(());
    }
    let part = path.with_extension("part");
    let status = Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--location"])
        .args(["--user-agent", USER_AGENT, "--output"])
        .arg(&part)
        .arg(url)
        .status()
        .map_err(|e| format!("curl: {e}"))?;
    if !status.success() {
        return Err(format!("downloading {url} failed"));
    }
    fs::rename(&part, path).map_err(|e| format!("{}: {e}", path.display()))
}
