//! What sets each named blunt weapon apart, in a sentence for its page and its
//! family's table. Every named weapon has one (`blunt_family::line_of` panics
//! otherwise). A line never tells of a hidden part: only its holder learns of
//! one.

pub(super) const LINES: &[(&str, &str)] = &[
    // Clubs
    (
        "War Club",
        "A long wooden club with a heavy knob or a thickened end.",
    ),
    (
        "Truncheon",
        "A plain, round stick of hard wood, a watchman's weapon.",
    ),
    (
        "Blackjack",
        "Lead sewn in leather on a short, springy grip, near silent.",
    ),
    ("Sap", "A flat pouch of lead in leather, near silent."),
    (
        "Shillelagh",
        "A knobbed stick of blackthorn, long enough to walk with.",
    ),
    (
        "Knobkerrie",
        "A slim stick with a round knob, swung or thrown.",
    ),
    (
        "Patu",
        "A short, flat club shaped like a paddle, of hard wood or bone, struck edge first.",
    ),
    (
        "Waddy",
        "A long, heavy throwing stick with a knob or a crook at the end.",
    ),
    (
        "Kanabō",
        "A great two-handed club of oak, studded with iron.",
    ),
    (
        "Rungu",
        "A short throwing club with a heavy knob, light enough to carry everywhere.",
    ),
    (
        "Gunstock War Club",
        "A flat wooden club bent like a gun's stock, striking with the crook.",
    ),
    (
        "Throwing Club",
        "A short, heavy-ended club made to be thrown as well as swung.",
    ),
    ("Crowbar", "A bar of iron with a crooked end, for prising."),
    // Maces
    (
        "Flanged Mace",
        "A metal head of upright flanges that bite into armour.",
    ),
    (
        "Morning Star",
        "A ball bristling with spikes on a haft, short or long.",
    ),
    (
        "Gada",
        "A heavy round head on a haft, crowned with a spike.",
    ),
    (
        "Pernach",
        "A light mace with six or more flanges round its head.",
    ),
    (
        "Bulawa",
        "A round or pear-shaped head on a short haft, carried by leaders.",
    ),
    (
        "Goedendag",
        "A long club thickening towards its end, with an iron spike on top.",
    ),
    (
        "Plançon à Picot",
        "A long, iron-headed staff ending in a spike.",
    ),
    ("Aklys", "A small club thrown on a cord and pulled back."),
    // Hammers and picks
    (
        "Horseman's Pick",
        "A short pick on a one-handed haft, with a small hammer's face behind.",
    ),
    (
        "Obuch",
        "A hammer with a beak behind its face, on a long one-handed haft.",
    ),
    (
        "Ōtsuchi",
        "A huge wooden mallet on a long haft, swung in both hands.",
    ),
    (
        "Sagaris",
        "A light hammer with a beak or spike behind, held in one hand or two.",
    ),
    (
        "Lucerne Hammer",
        "A pole hammer with a beak behind its face and a long spike on top.",
    ),
    (
        "Bec de Corbin",
        "A pole with a beak like a crow's in front and a small hammer's face behind.",
    ),
    (
        "Hammer",
        "A small iron head on a short haft, with a claw, a wedge or a second face behind.",
    ),
    ("Mallet", "A block of wood or rawhide on a short haft."),
    (
        "Sledgehammer",
        "A heavy, flat-faced steel head on a long haft, swung in both hands.",
    ),
    (
        "Pickaxe",
        "A long iron point, with a second point or a flat blade behind, for breaking ground.",
    ),
    (
        "Splitting Maul",
        "A heavy steel face with a wedge behind, for splitting logs.",
    ),
    // Flails
    (
        "Military Flail",
        "A weight hung on a chain or thong from a long, two-handed handle.",
    ),
    (
        "Kisten",
        "A weight on a short thong or rope from a one-handed handle.",
    ),
    ("Nunchaku", "Two short sticks joined by a cord or chain."),
    (
        "Two-section Staff",
        "A long staff with a short stick hung from its end.",
    ),
    (
        "Three-section Staff",
        "Three sticks joined end to end, swung to wind round a foe.",
    ),
    (
        "Chigiriki",
        "A weight on a chain from the end of a long staff.",
    ),
    (
        "Threshing Flail",
        "A long handle with a swingle of wood hung from it by a thong, for beating grain.",
    ),
    // Chain and cord weapons
    (
        "Meteor Hammer",
        "Weights on a long chain or rope, whirled in both hands.",
    ),
    (
        "Rope Dart",
        "A dart on a long rope, thrown and pulled back, or swung.",
    ),
    (
        "Kusari-fundo",
        "A short chain with a weight at each end, small enough to keep in a closed hand.",
    ),
    (
        "Surujin",
        "A rope a few metres long with a weight at each end.",
    ),
    (
        "Slungshot",
        "A weight in a knotted rope, with a loop for the wrist.",
    ),
    // Staves
    (
        "Quarterstaff",
        "A long, plain staff of ash or oak, held in both hands.",
    ),
    ("Bō", "A long, plain staff, often tapering to its ends."),
    ("Jō", "A plain staff about shoulder high."),
    ("Gun", "A long staff of springy wood, tapering to its tip."),
    ("Lathi", "A staff of bamboo, sometimes bound with iron."),
    (
        "Makila",
        "A walking stick of carved wood with a knob at its top.",
    ),
    (
        "Walking Stick",
        "A stick to lean on, with a knob or a crook for a handle.",
    ),
    ("Hanbō", "A plain staff about as long as a leg."),
    (
        "Singlestick",
        "A stick of ash for one hand, for fencing practice.",
    ),
    (
        "Naboot",
        "A long staff of rattan or palm, held in both hands.",
    ),
    ("Eku", "An oar of hard wood, swung by its flat blade."),
    ("Shovel", "An iron spade on a long haft, for digging."),
    // Short sticks
    ("Baston", "A light stick of rattan, often used in pairs."),
    (
        "Tonfa",
        "A stick with a handle out from its side, held along the forearm.",
    ),
    (
        "Jitte",
        "An iron rod with a hook beside its grip to catch a blade.",
    ),
    (
        "Sai",
        "An iron rod with two curved prongs beside it, three points in all.",
    ),
    ("Tanbō", "A short, plain stick, held in one hand or two."),
    ("Tekkan", "A short bar of iron for one hand."),
    (
        "War Fan",
        "A fan of iron plates, folding or solid, that strikes and parries.",
    ),
    (
        "Yawara",
        "A short stick held in the fist, both ends standing out.",
    ),
    (
        "Kubotan",
        "A stick a hand long, held in the fist to strike with its end.",
    ),
    // Whips
    (
        "Bullwhip",
        "A long, tapering lash of plaited leather on a short handle, cracking loudly.",
    ),
    (
        "Stockwhip",
        "A long lash on a long handle, for driving cattle.",
    ),
    ("Sjambok", "A heavy, stiff whip of one piece of rawhide."),
    (
        "Knout",
        "A short handle with a heavy rawhide lash, a cruel whip.",
    ),
    (
        "Nagaika",
        "A short, thick whip of plaited leather, a horseman's.",
    ),
    (
        "Scourge",
        "A short handle with several lashes, often knotted.",
    ),
    (
        "Cat o' Nine Tails",
        "A long handle with nine knotted cords.",
    ),
    (
        "Chain Whip",
        "Iron rods joined by rings, swung to wind round a foe.",
    ),
    (
        "Riding Crop",
        "A long, stiff stick ending in a short flap of leather.",
    ),
    (
        "Quirt",
        "A short handle with a short, plaited lash, a rider's whip.",
    ),
    // Knuckledusters
    (
        "Brass Knuckles",
        "A bar of metal across the knuckles, with a hole for each finger.",
    ),
    (
        "Tekkō",
        "An iron bar over the knuckles, with points along it.",
    ),
    (
        "Vajra-mushti",
        "A knuckleduster with points standing out from the fist.",
    ),
    (
        "Cestus",
        "Leather thongs wound round the hand, sometimes weighted.",
    ),
];
