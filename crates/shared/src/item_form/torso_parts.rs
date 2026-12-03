//! Asking a torso piece for its own parts (smithing plan PR 9): mail's links,
//! weave and rings, sleeves, scales' shape and scales' or lamellae's size,
//! given to a rolled piece where its body has them and its grid allows them
//! (`TorsoForm::adopt`). Only torso armour and sets take them (`fields`); a
//! set is rolled around its torso, which is given them.

use super::ItemForm;
use super::request::{Field, RollRequest};
use crate::armour::torso::TorsoPart;

impl RollRequest {
    /// The torso parts it asks for, each with its option.
    pub fn torso_parts(&self) -> Vec<(Field, TorsoPart)> {
        let parts = [
            (Field::Links, self.links.map(TorsoPart::Links)),
            (Field::Weave, self.weave.map(TorsoPart::Weave)),
            (Field::Rings, self.rings.map(TorsoPart::Rings)),
            (Field::Sleeves, self.sleeves.map(TorsoPart::Sleeves)),
            (
                Field::ScaleShape,
                self.scale_shape.map(TorsoPart::ScaleShape),
            ),
            (Field::PlateSize, self.plate_size.map(TorsoPart::PlateSize)),
        ];
        (parts.into_iter())
            .filter_map(|(field, part)| Some((field, part?)))
            .collect()
    }
}

impl ItemForm {
    /// Gives a torso piece the parts `request` asks for: the first it can't
    /// have, if any (any part, for anything but a torso piece).
    pub(super) fn adopt_torso_parts(&mut self, request: &RollRequest) -> Result<(), Field> {
        for (field, part) in request.torso_parts() {
            let Self::Torso(torso) = self else {
                return Err(field);
            };
            if !torso.adopt(part) {
                return Err(field);
            }
        }
        Ok(())
    }
}
