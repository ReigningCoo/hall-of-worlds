//! What each ability does, in a line for its tip.

use super::Ability;

impl Ability {
    /// What it does, in a line for its tip.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Attack => "Strikes your target with what you hold, or without.",
            Self::Flutter => "Takes to the air for a moment.",
            Self::Kick => "Kicks your target a step away, or the closed door beside you.",
            Self::NightVision => "Sees in the dark.",
            Self::Trample => "Charges down whoever is in the way.",
            Self::Sneak => "Moves slowly and quietly while it is on.",
            Self::Search => {
                "Moves slowly, looking about for hidden places and secret doors, while it is on."
            }
            Self::PressOil => "Presses vegetables, nuts or seeds into a bottle of oil.",
            Self::PressJuice => "Presses fruit into juice, in a cask or vessel you carry.",
            Self::Alchemy => "Works herbs and liquids through your apparatus, step by step.",
            Self::CollectWater => {
                "Fills your empty bottles, one after another, at the water you face."
            }
            Self::FellTree => "Fells the tree you face with the one-handed axe you hold.",
            Self::CutKindling => "Splits a log into kindling with the one-handed axe you hold.",
            Self::MakeCampfire => {
                "Lights a campfire on the ground you face with kindling, or feeds the fire you face."
            }
            Self::Cook => "Cooks food through your tools, step by step, in rows that can join.",
            Self::Woodwork => "Works wood through your tools, step by step, into what you draft.",
            Self::Smith => "Works metal through your tools, step by step, into what you draft.",
            Self::Glassblowing => {
                "Melts sand into glass, or blows glass through your tools into what you form."
            }
            Self::Pottery => "Throws clay on a wheel, or fires and glazes it into what you form.",
            Self::Repair => {
                "Mends your most worn item with the right tools, or cleans a crafting tool."
            }
            Self::Jewellery => {
                "Casts and works metal, cuts and sets gems through your tools into what you design."
            }
            Self::Tailor => {
                "Spins, weaves and dyes through your tools, or cuts and sews cloth into what you design."
            }
            Self::Leatherwork => {
                "Tans hides in a Tannery's vat and works leather through your tools into what you draft."
            }
            Self::Place => {
                "Puts furniture down in your own room at the inn, or takes back what you put there."
            }
            Self::Magic => "Designs spells, step by step, for your spellbook.",
            Self::RangedAttack => {
                "Shoots or throws at your target with the ranged weapon you hold."
            }
            Self::Defend => {
                "Raises your guard for a moment; you attack and move slower until it is ready again."
            }
            Self::Bash => "Strikes your target with the shield you hold.",
            Self::DrawWeapon => {
                "Draws the weapon from your next sheath, putting back the one you hold if it can."
            }
            Self::Ferment => {
                "Sets a cask of juice, or of water with fruit or grain, fermenting with yeast."
            }
            Self::DetectTraps => {
                "Looks carefully for traps while on, telling what each is and finding its safety."
            }
            Self::DisarmTrap => {
                "Makes a trap beside you safe, leaving its parts; failing badly sets it off."
            }
            Self::SetTrap => "Sets a trap or trigger you carry beside you, to catch creatures.",
            Self::Tame => {
                "Offers food to a wild animal beside you, unaware or calm, to make it your pet."
            }
        }
    }
}
