//! `Finish`: how a made thing's surface looks beyond its material (glass and
//! pottery plan PR 5): blown glass keeps its glass's colour, fired clay its
//! glaze, so pictures draw them. Kept on vessels, bottles and wares.

use serde::{Deserialize, Serialize};

use crate::glass::GlassColour;
use crate::item::Item;
use crate::item_form::ItemForm;
use crate::pottery::Glazing;

use super::WareForm;

/// A surface's look: the colour of glass, or a glaze on fired clay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Finish {
    /// Blown from glass of this colour.
    Glass(GlassColour),
    /// Fired with this glaze.
    Glaze(Glazing),
}

impl Item {
    /// Its finish, if it is a vessel, bottle or ware made with one.
    pub fn finish(&self) -> Option<Finish> {
        match &self.form {
            Some(ItemForm::Vessel(vessel)) => vessel.finish,
            Some(ItemForm::Bottle(bottle)) => bottle.finish,
            Some(ItemForm::Ware(ware)) => ware.finish,
            _ => None,
        }
    }

    /// Given `finish`, kept on its form: a vessel's or bottle's own, a
    /// ware's (a ware of its usual material gets a form for it). Anything
    /// else is left as it is.
    pub fn set_finish(&mut self, finish: Finish) {
        match &mut self.form {
            Some(ItemForm::Vessel(vessel)) => vessel.finish = Some(finish),
            Some(ItemForm::Bottle(bottle)) => bottle.finish = Some(finish),
            Some(ItemForm::Ware(ware)) => ware.finish = Some(finish),
            None => {
                if let Some(material) = self.kind.usual_material() {
                    self.form = Some(ItemForm::Ware(WareForm {
                        material,
                        finish: Some(finish),
                    }));
                }
            }
            _ => {}
        }
    }
}
