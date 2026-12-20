# What the crafting panels' tools say they do (crafting panels plan PR 5):
# each Alchemy apparatus (shared::alchemy), each kitchen tool
# (shared::cooking) and each spell effect, as itself and after a Void
# (shared::spell::Part). First guesses, for the owner to change.

# A tool's tip: its name, then what it does.
craft-tool-tip = { $name }: { $does }

apparatus-does-mortar = grinds herbs into a Paste; with an oil, an Ointment; with pure alcohol, a Tincture. Only ever the first step.
apparatus-does-retort = infuses what comes before it in up to 500 ml of waters, oils, drinks or pure alcohol; a solid (Salt, Sulphur, Mercury, a vegetable) leans or changes its effects.
apparatus-does-alembic = distils a liquid down, fed a drink or pure alcohol: the stronger the drink, the more it reduces; drinks alone come over as pure alcohol, Salt Water leaves Salt.
apparatus-does-cupel = calcines what comes before it into a Powder, at three quarters of its strength, driving off its liquid.
apparatus-does-filter = filters what comes before it through a Powder: effects both hold add together, those only one holds are taken out.
apparatus-does-pelican = circulates what comes before it, changing nothing in it but making it a fifth purer, so of a better quality.

kitchen-does-knife = cuts and chops what goes in. Any knife or dagger will do.
kitchen-does-pan = fries over heat: a lit hearth or a campfire.
kitchen-does-cauldron = boils over heat, in water or milk put in or before it.
kitchen-does-bowl = mixes what goes in, cold; a long step churns.
kitchen-does-oven = bakes; only a lit hearth has one.
kitchen-does-sieve = strains off the water or milk in what goes through it; milk loses its whey.
kitchen-does-mortar = pounds what goes in into a paste, for spices and sauces.

# A spell effect's tip: what it does, then what it does after a Void in its
# step (the reversed part's own noun from spell.ftl).
spell-effect-tip = { $name }: { $does }. After a Void, { $reversed }: { $reversed-does }.
spell-effect-void = Void: reverses every effect after it in its step; a second Void puts them back. Alone in a step, it dispels: each Void takes one cast's time off the spell effect ending soonest.
spell-effect-unchanged = { $name }: { $does }. Void has no effect on it.

spell-does-fire = harms by fire, dries the wet, and lights a fireplace with kindling in its basket; with Water in the same step, scalding steam
spell-does-cold = harms by cold
spell-does-water = soaks creatures and puts out campfires and fires; with Air in the same step, a harmless fog that hides and muffles
spell-does-ice = chills creatures, slowing them, and freezes water round where it lands to walk on
spell-does-air = knocks creatures away from where the where came from; with Water in the same step, a harmless fog that hides and muffles
spell-does-vacuum = pulls creatures in towards where the where came from
spell-does-earth = holds a creature still for a time, against its Will
spell-does-stoneskin = makes a creature take less harm for a time
spell-does-identify = shows whether what is worn is magical, blessed or cursed, and finds secret doors round where it lands
spell-does-conceal = hides again what Identify showed of what is worn
spell-does-curse = weakens a creature's blows for a time, against its Aura
spell-does-uncurse = lifts curses, and the curses on what is worn
spell-does-illusion = raises a creature's Defence for a time
spell-does-disillusion = ends Illusions
spell-does-warding = raises a creature's resistance to magic for a time
spell-does-dispel = ends every spell's effect on a creature
spell-does-heal = restores Health
spell-does-harm = harms
spell-does-poison = drains Health over time
spell-does-cure = cures poisons
spell-does-teleport = moves the target, on its next click, to a cell it has seen within 10 cells
spell-does-anchor = holds a creature from teleporting for a time
spell-does-light = makes a creature glow, or the spots it lands on, and ends Darkness
spell-does-darkness = leaves a creature with no light of its own, and ends a Light
spell-does-haste = makes a creature quicker for a time
spell-does-slow = makes a creature slower for a time
spell-does-calm = calms a creature, so it stops fighting
spell-does-fear = frightens a creature, so it flees the caster
spell-does-blessing = raises every attribute for a time
spell-does-weakness = lowers every attribute for a time
spell-does-levitate = floats a creature over holes and water for a time
spell-does-grounding = ends Levitate
spell-does-mana = gives Mana, out of what the spell cost
spell-does-drain = drains Mana, giving it to the caster

# A made thing's dose in its popup (a paste or a powder): "Strength +4".
item-dose = { $stat } { $amount }
# A known dose that does nothing drunk or rubbed on (too weak, or lowering
# Darkvision).
item-dose-nothing = { $line }: does nothing

woodwork-does-saw = saws a log into planks, more of it by Sawing; the offcuts come back as kindling. A step of its own, with no plan.
woodwork-does-axe = hews: roughs out what is made, a bow's stave or a boomerang. Any one-handed axe will do.
woodwork-does-froe = rives a log along its grain into staves, or billets if asked: stronger wood for bows, hafts and casks. A step of its own, with no plan.
woodwork-does-drawknife = shaves staves and billets into shafts, with no plan; in a plan it shapes, planes and tillers.
woodwork-does-chisel = carves and bores: arrowheads, a blowgun's bore, joints.
woodwork-does-lathe = turns round things: bowls, taps, handles. Only a Workbench has one.
woodwork-does-mallet = joins the parts in its boxes; at a lit fire it bends staves, hardens points and toasts a cask. Blunt weapons' Mallet.
smithing-does-forge = hammers hot metal on an anvil: an ingot drawn out into a blade, a sheet, scales or a head. Needs a lit forge, a smith's hammer and tongs; a carried Small Anvil takes pieces up to 500 g.
smithing-does-weld = welds two ingots in its boxes and folds them again and again into one pattern-welded ingot: each fold more time and Endurance, helping up to 20. Hot, at an anvil.
smithing-does-swage = shapes in a swage block with fullers: a blade's profile, scales punched and dished. Hot.
smithing-does-raise = raises sheet over stakes into a plate's shape. Cold work: copper, bronze and brass crack if worked cold too often without a hot step between.
smithing-does-draw = draws an ingot through a draw plate into wire and coils it into rings for mail. Cold work.
smithing-does-weave-mail = weaves rings into mail with pliers and a rivet set: long work. Cold work.
smithing-does-harden = quenches in the slack tub, with a bottle of brine, water, oil or a potion in a box: steel hardens, then is tempered. A quench can fail, leaving the blank a step poorer to finish again. Hot.
smithing-does-sharpen = grinds and hones an edge on the grindstone.
smithing-does-finish = files and polishes: armour's finish.
smithing-does-fit = fits the parts together in a vise: a hilt, rivets and straps. After the quench.
smithing-does-found = melts metal in the crucible and casts it in moulds: heads and bars cast instead of forged, or two ingots melted into bronze or brass, or iron with kindling into steel. Hot.
leatherwork-does-round-knife = cuts the pieces out of leather: size, shape, height and toe. Clicking; straps and cords are only cut.
leatherwork-does-awl = sews with thread or a sinew, and sets rivets and buckles: how it is built and fastened. Stitching.
leatherwork-does-last = shapes wet leather over a form: a shoe's heel and fit; with a bottle of water in a box, hardens vegetable-tanned leather in hot water. Moulding.
leatherwork-does-stamps = tools the finished leather: decoration and dye, and a bottle of oil or a potion as its finish. Tooling.
leatherwork-does-vat = the Tannery's Vat: a hide in its boxes with what tans it soaks on world time, then comes out as leather. Bark gives Leather, alum, salt, flour and egg Suede, a brain or oil Buff Leather, alum on a pelt Fur, ash Rawhide or Parchment. Alone on the row.
tailoring-does-cards = cards raw fibre or tow, or combs it (the choice under the steps; combing leaves a quarter as tow, and spins finer). Carding.
tailoring-does-spindle = spins readied fibre into thread, graded Coarse, Medium or Fine; a second Spindle plies it. Quicker and finer at a Spinning Wheel. Spinning.
tailoring-does-band-loom = weaves thread into cloth: plain or twill, striped, checked or tartan from two colours, lawn or net (the choices under the steps). Narrow bands only, wide cloth at a Loom. Weaving.
tailoring-does-vat = a heated bath: bottles of Dye colour what is in it; a bottle of water fulls wool cloth or felts loose wool; a potion last bathes a garment in it. Needs a lit fire. Dyeing.
tailoring-does-shears = cuts a design out of cloth, giving offcuts back: what it is and how it is built. Cutting Out.
tailoring-does-needle = sews it with thread, and quilts padding in layers: its finish. Sewing.

## The Jewellery panel's tools (jewellery plan PR 4): what each step does, then
## its sub-skill.

jewellery-does-crucible = melts an ingot and casts it: a ring's band, a chain's or torc's bar, a mount or a charm. Needs a furnace: a lit Jeweller's Bench or Forge. Casting.
jewellery-does-draw-plate = draws a bar into wire: a chain's thickness. Wiredrawing.
jewellery-does-hammer = shapes a band on the mandrel (profile, width, a hammered surface), or a torc and its ends. Forming.
jewellery-does-pliers = links a chain, twists a band or torc; over both rows, joins an ornament by a jump ring. Linking.
jewellery-does-blowpipe = solders a band's ends, settings for the stones and bails; over both rows, joins an ornament to its strand. Needs a flame. Soldering.
jewellery-does-graver = engraves a surface, beast-head ends and seats for the stones. Engraving.
jewellery-does-burnisher = sets cut stones, polishes, and finishes the piece, last; a potion in its box gives a weak lasting bonus. Alone, takes a piece's stones out and sets those given. Burnishing.
jewellery-does-lap = cuts a rough gem with an abrasive into the cut chosen under the steps; a faceted stone comes out a size smaller. A Lapidary Wheel's own. Gem Cutting.

## The Glassblowing panel's tools (glass and pottery plan PR 5): what each
## step does, then its sub-skill.

glassblowing-does-glass-pot = melts Sand with a flux (Ash for green glass, Soda with Lime for clear, a Lead ingot for crystal), cullet and a colourant (a Gold ingot in lead glass for ruby) into glass. Alone on the row. Melting.
glassblowing-does-blowing-iron = gathers from a piece of glass and blows it, free or into a mould: what vessel it becomes. Blowing.
glassblowing-does-jacks = necks, opens and shapes the bubble. Not needed when blown into a mould, but then a step plainer. Shaping.
glassblowing-does-pontil = carries the piece for its rim, handle, foot or arms: goblets, jugs and the alchemist's glass are finished on it. Finishing.
glassblowing-does-lehr = the Glass Furnace's own: cools the piece slowly so it doesn't crack. Left out, the chance is halved and the piece a step poorer. Annealing.

## The Pottery panel's tools (glass and pottery plan PR 5): what each step
## does, then its sub-skill.

pottery-does-wedging-wire = cuts and slams the clay, wedging in Sand or Grog to temper it; clay left unwedged throws worse. Wedging.
pottery-does-wheel = throws the pot: what it is and how big. The Potter's Wheel's own; learnt by throwing on one. Throwing.
pottery-does-turning-tool = trims a foot, pulls a handle: jugs, tankards and bowls need it. Turning.
pottery-does-glaze-mop = lays a glaze on after the first firing: lead (green with a Copper Oxide), tin, ash or celadon, then the Kiln again. Salt needs no mop. Glazing.
pottery-does-kiln = dries and fires Greenware, and fires it again after glazing (or with salt thrown in). The Kiln's own, lit; learnt by firing in one. Firing.
