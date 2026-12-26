//! A dragon's body in each of its forms (`sheet::DragonForm`, dragons plan, owner): one
//! kind with one kind of head, scales, crest and legs, heavy with a pair of leather wings
//! or two beside them (`Wings::Beside`), or long and thin with none (`Parts::winds`).

use super::super::Layout;
use super::super::measured::{Measured, MeasuredRing};
use super::super::parts::{Feet, Horns, NONE, Parts, Tail, Wings};
use super::drawn_heads::DRAKE_HEAD;
use super::sexes::{Sex, Sexes};
use super::{Beast, Fourfoot, Plan};
use crate::creature::CreatureKind;
use crate::gender::Gender;
use crate::livestock::Stage;
use crate::sheet::{Appearance, DragonForm};

/// A dragon with a pair of wings: about 1.5 m at the withers and 6 m long.
pub(super) const DRAGON: Beast = Beast {
    name: "Dragon",
    plan: Plan::Fourfoot(HEAVY_BODY),
    parts: WINGED,
    sexes: Some(sexes(WINGED)),
};

const HEAVY_BODY: Fourfoot = Fourfoot {
    withers: 1550,
    body: 1560,
    barrel: (360, 440),
    fore: [195, 150, 108, 90],
    hind: [235, 170, 112, 92],
    foot: 400,
    neck: (1450, 44, 175),
    head: (860, 14, &DRAKE_HEAD),
    coat: 0,
    measured: &HEAVY,
};

/// Long, thin and low, as deep at the hips as at the shoulders.
const LONG_BODY: Fourfoot = Fourfoot {
    withers: 1080,
    body: 2800,
    barrel: (215, 215),
    fore: [120, 95, 68, 58],
    hind: [135, 104, 72, 60],
    foot: 270,
    neck: (1150, 44, 145),
    head: (760, 12, &DRAKE_HEAD),
    coat: 0,
    measured: &LONG,
};

const fn ring(along: i32, half: i32, belly: i32, back: i32) -> MeasuredRing {
    MeasuredRing {
        along,
        half,
        belly,
        back,
    }
}

/// Deep in the chest, for the wings, and drawn up at the loins.
const HEAVY: Measured = Measured {
    source: "drawn by hand",
    hips: 820,
    shoulders: 1000,
    rings: [
        ring(-110, 132, 640, 900),
        ring(20, 208, 545, 965),
        ring(150, 222, 530, 985),
        ring(290, 206, 535, 975),
        ring(430, 216, 500, 975),
        ring(570, 244, 440, 990),
        ring(710, 262, 390, 1010),
        ring(850, 258, 370, 1025),
        ring(980, 215, 440, 1020),
        ring(1100, 150, 590, 1000),
    ],
};

/// A trunk all but as thick from end to end, a little fuller at the hips and shoulders.
const LONG: Measured = Measured {
    source: "drawn by hand",
    hips: 800,
    shoulders: 1000,
    rings: [
        ring(-70, 128, 660, 935),
        ring(10, 178, 600, 975),
        ring(110, 190, 585, 985),
        ring(250, 184, 590, 975),
        ring(400, 186, 585, 975),
        ring(550, 192, 580, 980),
        ring(700, 198, 575, 985),
        ring(850, 204, 570, 995),
        ring(970, 190, 590, 1000),
        ring(1050, 152, 660, 985),
    ],
};

const WINGED: Parts = Parts {
    tail: 2600,
    tail_shape: Tail::Reptile,
    feet: Feet::Digitigrade,
    sprawl: true,
    raised: true,
    horns: Horns::Dragon,
    horn_length: 700,
    crest: 200,
    wings: Wings::Beside(1),
    wing: 4000,
    ..NONE
};

const FOUR_WINGED: Parts = Parts {
    wings: Wings::Beside(2),
    wing: 3500,
    ..WINGED
};

const WINGLESS: Parts = Parts {
    tail: 3000,
    horn_length: 560,
    crest: 170,
    wings: Wings::None,
    wing: 0,
    winds: true,
    ..WINGED
};

/// As drakes': females bigger, males with the longer horns.
const fn sexes(parts: Parts) -> Sexes {
    let horns = parts.horn_length;
    Sexes {
        male: Sex {
            horn_length: horns * 115 / 100,
            size: 960,
            ..Sex::of(parts)
        },
        female: Sex {
            horn_length: horns * 85 / 100,
            size: 1060,
            ..Sex::of(parts)
        },
    }
}

impl DragonForm {
    fn beast(self) -> Beast {
        let (body, parts) = match self {
            Self::Winged => (HEAVY_BODY, WINGED),
            Self::FourWinged => (HEAVY_BODY, FOUR_WINGED),
            Self::Wingless => (LONG_BODY, WINGLESS),
        };
        Beast {
            plan: Plan::Fourfoot(body),
            parts: Parts {
                animal: Some(CreatureKind::Dragon),
                ..parts
            },
            sexes: Some(sexes(parts)),
            ..DRAGON
        }
    }
}

impl Layout {
    /// A kind's body in a dragon's form, neutral and grown; its usual one with none
    /// (`Layout::at_size`).
    pub fn in_form(kind: CreatureKind, form: Option<DragonForm>) -> Option<Layout> {
        match form {
            Some(form) => Some(form.beast().layout()),
            None => Layout::at_size(kind),
        }
    }

    /// The body of a creature with this look: a dragon's in its form, any other's as
    /// `Layout::of_stage`.
    pub fn of_look(
        kind: CreatureKind,
        gender: Gender,
        stage: Stage,
        look: &Appearance,
    ) -> Option<Layout> {
        let Some(form) = look.dragon_form(kind) else {
            return Layout::of_stage(kind, gender, stage);
        };
        let beast = form.beast();
        let grown = beast.sexed(beast.layout(), gender);
        Some(beast.at_stage(kind, grown, stage))
    }
}

#[cfg(test)]
mod tests;
