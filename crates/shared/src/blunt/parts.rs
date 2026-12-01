//! The parts a blunt weapon is described by: how it is built, its head, what
//! is on top of and behind it, its haft, joins, fittings and finish.

use serde::{Deserialize, Serialize};

/// How the striking part meets the handle, which decides how its lengths are
/// measured and which cells of the size grid it may be made in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Build {
    /// A stick or staff and nothing else: its head is 0 long.
    Shaft,
    /// One piece, thicker towards the striking end: clubs.
    Thickened,
    /// A head on the end of a haft: maces.
    Top,
    /// A head across the haft, as an axe's: hammers and picks. Its head is
    /// measured from face to back, and adds nothing to the length carried.
    Side,
    /// A head on a chain, rope, thong or hinge from the handle: flails.
    Joined,
    /// Weights on a chain or cord with no handle: its handle is the cord.
    Cord,
    /// A handle and a flexible lash: its head is the lash.
    Lash,
    /// On the hand: its head is how far it goes across the knuckles.
    Hand,
}

/// The striking part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Head {
    /// A plain end: sticks and staves.
    Plain,
    Thickened,
    Knob,
    /// Flat, as a patu or an oar.
    Paddle,
    /// A crook or bend: the gunstock club, the waddy, the crowbar's end.
    Crook,
    /// Lead in leather: blackjacks, coshes and saps.
    Sap,
    Disc,
    Pear,
    Flanged,
    SpikedBall,
    Studded,
    /// A big block of wood: mallets, the ōtsuchi.
    Block,
    /// A hammer face (`Face` says how).
    Face,
    /// A pick or beak in front.
    Pick,
    /// A shovel's blade, struck with the flat.
    Spade,
    Weight,
    Dart,
    /// Another stick: nunchaku, sectional staves, the threshing flail's swingle.
    Stick,
    Lash,
    /// Iron rods joined by rings: the chain whip.
    Rods,
    /// A bar across the knuckles.
    Bar,
    /// Thongs wound round the hand: the cestus.
    Wraps,
    /// A handle out from the side: the tonfa.
    SideHandle,
    /// A hook to catch a blade: the jitte.
    Hook,
    /// Three prongs: the sai.
    Prongs,
    /// A folding iron fan, or a solid one.
    Fan,
}

/// A hammer's face.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Face {
    /// No face: not a hammer.
    None,
    Flat,
    Crowned,
    /// Split into points, so it doesn't glance off.
    Split,
}

/// What is on the very top of the haft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Top {
    None,
    ShortSpike,
    LongSpike,
}

/// What is behind a head across the haft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Back {
    None,
    Beak,
    Spike,
    /// A small hammer face behind a pick.
    Peen,
    Claw,
    Wedge,
    /// A second point, as a pickaxe's.
    Pick,
    /// A flat blade across, as a pickaxe's other end: too blunt to cut.
    Adze,
}

/// A haft's shape, cut across.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Section {
    Round,
    Square,
    Hexagonal,
    Octagonal,
}

/// How a stick or staff narrows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Taper {
    None,
    ToEnds,
    ToTip,
}

/// What joins a head to its handle, or is a cord weapon's cord.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Join {
    None,
    Chain,
    Rope,
    Thong,
    Rings,
}

/// A part kept out of sight, its damage only in reach of the skilled (blunt
/// weapons plan PR 9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hidden {
    None,
    Spike,
    Blade,
    Chain,
}

/// How much has been done to make it look good.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Decoration {
    Plain,
    Carved,
    /// Brass tacks.
    Tacks,
    Inlaid,
    Engraved,
    Tasselled,
    /// Soot-black, as a shillelagh.
    Blackened,
}

/// How loud its blows are (`shared::noise`, blunt weapons plan PR 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Loudness {
    Silent,
    Quiet,
    Ordinary,
    /// A whip's crack.
    Loud,
}
