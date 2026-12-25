//! Files that playlists and sound banks name, the game's or a mod's: each
//! path checked before it is loaded, as Bevy panics on one it can't read and
//! gives one it refuses a handle that neither loads nor fails.

use bevy::asset::AssetPath;

/// `file` as a path to load from the assets folder, or why it can't be one.
pub fn asset_file(file: &str) -> Result<AssetPath<'static>, String> {
    let path = AssetPath::try_parse(file).map_err(|error| error.to_string())?;
    if path.path().as_os_str().is_empty() {
        return Err("the path is empty".to_owned());
    }
    if path.is_unapproved() {
        return Err("the path leads out of the assets folder".to_owned());
    }
    Ok(path.into_owned())
}

#[cfg(test)]
mod tests;
