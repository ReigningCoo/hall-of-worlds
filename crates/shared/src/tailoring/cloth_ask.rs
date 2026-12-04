//! What the loom is asked to weave (tailoring plan PR 3): the weave, the
//! pattern from the thread colours given (stripes, checks, tartan) and
//! lawn or net, checked against the thread and the loom. A Band Loom
//! weaves plain and twill only; velvet, brocade and damask wait for PR 4's
//! Loom bench.

use serde::{Deserialize, Serialize};

use super::{Grade, ProcessRefused};
use crate::clothing::{Pattern, Weave};
use crate::material::Material;
use crate::underclothes::Cloth;

/// The Band Loom's (or Loom's) options.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ClothAsk {
    pub weave: Weave,
    pub pattern: Pattern,
    pub cloth: Cloth,
}

impl Default for ClothAsk {
    fn default() -> Self {
        Self {
            weave: Weave::Plain,
            pattern: Pattern::Plain,
            cloth: Cloth::Plain,
        }
    }
}

impl ClothAsk {
    /// Checks it for thread of `material` and `grade` in `colours` distinct
    /// colours (the natural one counting), on a Loom bench or not.
    pub fn check(
        &self,
        material: Material,
        grade: Grade,
        colours: usize,
        loom: bool,
    ) -> Result<(), ProcessRefused> {
        match self.weave {
            Weave::Plain | Weave::Twill => {}
            Weave::Velvet | Weave::Brocade | Weave::Damask if !loom => {
                return Err(ProcessRefused::NeedsLoom);
            }
            Weave::Velvet if matches!(material, Material::Silk | Material::Wool) => {}
            Weave::Velvet | Weave::Brocade | Weave::Damask if material == Material::Silk => {}
            _ => return Err(ProcessRefused::Weave),
        }
        let patterned = match self.pattern {
            Pattern::Plain => false,
            Pattern::Striped | Pattern::Checked => true,
            Pattern::Tartan => {
                if material != Material::Wool || self.weave != Weave::Twill {
                    return Err(ProcessRefused::Pattern);
                }
                true
            }
        };
        if patterned != (colours == 2) || colours > 2 {
            return Err(ProcessRefused::Pattern);
        }
        let plain = self.weave == Weave::Plain && self.pattern == Pattern::Plain;
        match self.cloth {
            Cloth::Plain => Ok(()),
            Cloth::Lawn if plain && material == Material::Linen && grade == Grade::Fine => Ok(()),
            Cloth::Net if plain => Ok(()),
            _ => Err(ProcessRefused::Cloth),
        }
    }
}
