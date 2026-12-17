//! Each ability's icon: a game-icons.net icon drawn by `cargo xtask icons` (each one
//! must be listed in `xtask/icons.txt`).

use shared::ability::Ability;

use crate::common::MAGIC_ICON;

/// Where an ability's icon is, in the assets.
pub(super) fn icon_path(ability: Ability) -> &'static str {
    match ability {
        Ability::Attack => "icons/lorc/pointy-sword.png",
        Ability::Flutter => "icons/lorc/feathered-wing.png",
        Ability::Kick => "icons/delapouite/high-kick.png",
        Ability::Defend => "icons/delapouite/shield-opposition.png",
        Ability::NightVision => "icons/delapouite/night-vision.png",
        Ability::Trample => "icons/lorc/boot-stomp.png",
        Ability::Sneak => "icons/skoll/footsteps.png",
        Ability::PressOil => "icons/delapouite/olive.png",
        Ability::Alchemy => "icons/lorc/round-bottom-flask.png",
        Ability::CollectWater => "icons/delapouite/water-flask.png",
        Ability::FellTree => "icons/lorc/wood-axe.png",
        Ability::CutKindling => "icons/delapouite/axe-in-log.png",
        Ability::PressJuice => "icons/delapouite/manual-juicer.png",
        Ability::Ferment => "icons/delapouite/barrel.png",
        Ability::MakeCampfire => "icons/lorc/campfire.png",
        Ability::Cook => "icons/delapouite/cooking-pot.png",
        // As its skill, Woodwork.
        Ability::Woodwork => "icons/delapouite/wood-beam.png",
        // As its tool, the anvil.
        Ability::Smith => "icons/lorc/anvil.png",
        // As what it starts from, a hide.
        Ability::Leatherwork => "icons/delapouite/animal-hide.png",
        // As its last tool, the needle.
        Ability::Tailor => "icons/lorc/sewing-needle.png",
        // As what it makes and sets, gems.
        Ability::Jewellery => "icons/lorc/gems.png",
        // As what each makes: a flask, and a pot (their shops' signs).
        Ability::Glassblowing => "icons/lorc/round-bottom-flask.png",
        Ability::Pottery => "icons/delapouite/amphora.png",
        Ability::Place => "icons/caro-asercion/armchair.png",
        Ability::Magic => MAGIC_ICON,
        Ability::RangedAttack => "icons/delapouite/bow-arrow.png",
        Ability::Bash => "icons/delapouite/shield-bash.png",
        Ability::DrawWeapon => "icons/delapouite/sword-brandish.png",
        // As crafting's, a hammer and nails.
        Ability::Repair => "icons/lorc/hammer-nails.png",
        Ability::Search => "icons/lorc/magnifying-glass.png",
        // A mask of a sprung trap, a wolf trap set, a mantrap.
        Ability::DetectTraps => "icons/lorc/trap-mask.png",
        Ability::DisarmTrap => "icons/lorc/mantrap.png",
        Ability::SetTrap => "icons/lorc/wolf-trap.png",
        // A paw with a heart, a pet.
        Ability::Tame => "icons/lorc/paw-heart.png",
    }
}
