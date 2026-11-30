//! What sets each ranged weapon apart, in a sentence for its page and its family's
//! table. Every design has one (`ranged_family::line_of` panics otherwise).

pub(super) const LINES: &[(&str, &str)] = &[
    ("Bow", "A bow of no clearer kind."),
    (
        "Short Bow",
        "A bow shorter than its archer, quick to handle and to carry.",
    ),
    (
        "Longbow",
        "A tall self bow of one piece of wood, about its archer's height.",
    ),
    (
        "Flatbow",
        "A self bow with broad, flat limbs, wider than they are thick.",
    ),
    (
        "Composite Bow",
        "A short bow of horn, wood and sinew, far stronger than its size.",
    ),
    (
        "Recurve Bow",
        "A bow whose tips curl forwards, away from the archer, to throw harder.",
    ),
    (
        "English Longbow",
        "The yew war bow, as tall as a man, with horn nocks.",
    ),
    ("Welsh Bow", "A rough, heavy longbow of elm, drawn hard."),
    (
        "Holmegaard Bow",
        "An ancient flatbow whose wide paddle limbs narrow into a slim grip.",
    ),
    (
        "Turkish Bow",
        "A small, tightly curved composite bow made for shooting far.",
    ),
    (
        "Mongol Bow",
        "A composite bow with long stiff ears at its tips, made for the saddle.",
    ),
    (
        "Manchu Bow",
        "A large composite bow with very long ears, shooting heavy arrows.",
    ),
    (
        "Gakgung",
        "A short, strongly recurved composite bow of horn and bamboo.",
    ),
    (
        "Yumi",
        "A very tall laminated bow gripped a third of the way up, lacquered and bound with rattan.",
    ),
    (
        "Steel Bow",
        "A rare bow of steel, asking far more strength than any of wood.",
    ),
    ("Crossbow", "A crossbow of no clearer kind."),
    ("Light Crossbow", "A small crossbow spanned by hand."),
    (
        "Heavy Crossbow",
        "A crossbow with a steel prod, spanned with a hook or a windlass.",
    ),
    (
        "Arbalest",
        "The heaviest crossbow, its steel prod spanned with a windlass or a cranequin.",
    ),
    (
        "Gastraphetes",
        "The Greek belly bow, spanned by leaning on the curved rest at its butt.",
    ),
    (
        "Repeating Crossbow",
        "A light crossbow with a magazine of bolts on top, worked with a lever.",
    ),
    (
        "Bullet Crossbow",
        "A crossbow with a doubled string and a pouch, shooting stones and pellets.",
    ),
    (
        "Lockbow",
        "A light crossbow with a simple lock, spanned by hand.",
    ),
    (
        "Slurbow",
        "A crossbow with a barrel along its stock to guide the bolt.",
    ),
    (
        "Sling",
        "A pouch on two cords, whirled and let go to throw a stone or a bullet.",
    ),
    (
        "Staff Sling",
        "A sling on the end of a staff, held in both hands, throwing heavier shot further.",
    ),
    (
        "Throwing Dart",
        "A short, weighted dart with flights, thrown by hand.",
    ),
    (
        "Plumbata",
        "A Roman dart with a lead weight behind its iron head.",
    ),
    (
        "Throwing Star",
        "A flat star of steel points round a hole, thrown spinning.",
    ),
    ("Shuriken", "A small four-pointed throwing star."),
    (
        "Chakram",
        "A flat steel ring with a sharpened outer edge, thrown spinning.",
    ),
    (
        "Throwing Iron",
        "An African iron with blades branching from its shaft, thrown to cut whichever way it lands.",
    ),
    (
        "Throwing Stick",
        "A plain, slightly curved stick, thrown at small game.",
    ),
    (
        "Throwing Club",
        "A club swelling to a heavy end, thrown or swung.",
    ),
    (
        "Kylie",
        "A long, flat curved hunting stick of hard wood that flies straight and does not come back.",
    ),
    (
        "Knobkerrie",
        "A shaft with a round knob at its end, thrown or swung.",
    ),
    ("Rungu", "A throwing club with a heavy, egg-shaped head."),
    (
        "Waddy",
        "A heavy club with a flattened head, thrown or swung.",
    ),
    (
        "Valari",
        "A crescent-shaped throwing club from southern India, of wood or iron.",
    ),
    (
        "Boomerang",
        "A bent, flat throwing stick shaped to fly in a curve.",
    ),
    (
        "Bolas",
        "Two to four weights joined by cords, thrown to wrap round legs.",
    ),
    (
        "Throwing Net",
        "A round net with weights along its edge, thrown to catch and hold.",
    ),
    (
        "Lasso",
        "A rope with a running noose, thrown to catch and pulled to hold.",
    ),
    ("Reata", "A long lasso of braided rawhide."),
    (
        "Blowgun",
        "A long tube that shoots light darts and clay pellets with a breath.",
    ),
    (
        "Sumpitan",
        "A Bornean blowgun with a spear blade bound to its end.",
    ),
    (
        "Spear-thrower",
        "A stick with a spur at its end, lengthening the arm to throw darts harder.",
    ),
    (
        "Atlatl",
        "A spear-thrower with finger loops and a stone weight along it.",
    ),
    ("Woomera", "A broad, hollowed spear-thrower of hard wood."),
];
