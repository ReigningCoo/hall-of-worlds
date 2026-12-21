//! Sound banks as Bevy assets: `.sounds.ron` files.

use std::io;

use bevy::asset::{AssetLoader, LoadContext, io::Reader};
use bevy::prelude::*;

use super::bank::BankFile;

/// A sound bank file.
#[derive(Asset, TypePath)]
pub(super) struct BankAsset(pub BankFile);

#[derive(Default, TypePath)]
pub(super) struct BankLoader;

impl AssetLoader for BankLoader {
    type Asset = BankAsset;
    type Settings = ();
    type Error = io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<BankAsset, io::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let file = ron::de::from_bytes(&bytes)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
        Ok(BankAsset(file))
    }

    fn extensions(&self) -> &[&str] {
        &["sounds.ron"]
    }
}
