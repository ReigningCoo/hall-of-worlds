//! The words a shield's page uses for how it is made and what is on it.

use shared::shield::{Boss, Extra, Facing, Grip, Pattern, Profile, Rim};

pub(super) fn facing(facing: Facing) -> &'static str {
    match facing {
        Facing::None => "nothing",
        Facing::Rawhide => "rawhide",
        Facing::Leather => "leather",
        Facing::Canvas => "canvas",
        Facing::Parchment => "parchment",
        Facing::Gesso => "canvas under gesso",
        Facing::Bronze => "a bronze skin",
        Facing::Feathers => "feathers",
    }
}

pub(super) fn rim(rim: Rim) -> &'static str {
    match rim {
        Rim::None => "none",
        Rim::Rawhide => "stitched rawhide",
        Rim::Leather => "leather",
        Rim::Iron => "iron",
        Rim::Bronze => "bronze",
        Rim::Rattan => "rattan",
    }
}

pub(super) fn boss(boss: Boss) -> &'static str {
    match boss {
        Boss::None => "none",
        Boss::Domed => "a domed boss",
        Boss::Conical => "a conical boss",
        Boss::Spiked => "a spiked boss",
        Boss::Spindle => "a long spindle boss",
        Boss::Spine => "a spine down the middle",
    }
}

pub(super) fn grip(grip: Grip) -> &'static str {
    match grip {
        Grip::Fist => "a bar behind the boss",
        Grip::Handle => "a handle",
        Grip::Enarmes => "straps for the forearm and hand",
        Grip::Argive => "a band for the forearm and a handle at the rim",
        Grip::Staff => "a handle on a staff down the back",
    }
}

pub(super) fn profile(profile: Profile) -> &'static str {
    match profile {
        Profile::Flat => "flat",
        Profile::Dished => "dished",
        Profile::Curved => "curved round you",
        Profile::Ridged => "ridged down the middle",
        Profile::RolledEdge => "dished, its edge rolled back",
    }
}

pub(super) fn pattern(pattern: Pattern) -> &'static str {
    match pattern {
        Pattern::Bare => "bare",
        Pattern::Plain => "painted one colour",
        Pattern::Halves => "painted in halves",
        Pattern::Quarters => "painted in quarters",
        Pattern::Cross => "a painted cross",
        Pattern::SunWheel => "a painted sun wheel",
        Pattern::Arms => "a coat of arms",
        Pattern::Studs => "rings of studs",
        Pattern::Embossed => "embossed",
        Pattern::Lacquer => "lacquered",
        Pattern::Strips => "strips of hide",
    }
}

pub(super) fn extra(extra: Extra) -> &'static str {
    match extra {
        Extra::Spike => "a spike",
        Extra::Point => "a point on its lower edge",
        Extra::Prongs => "prongs",
        Extra::Lantern => "a lantern",
        Extra::Horns => "steel tips on its horns",
        Extra::Staff => "a staff down the back, its foot sharpened",
    }
}
