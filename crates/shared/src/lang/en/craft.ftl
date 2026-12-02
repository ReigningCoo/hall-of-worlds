# What the crafting panels' tools say they do (crafting panels plan PR 5):
# each Alchemy apparatus (shared::alchemy), each kitchen tool
# (shared::cooking) and each spell effect, as itself and after a Void
# (shared::spell::Part). First guesses, for the owner to change.

# A tool's tip: its name, then what it does.
craft-tool-tip = { $name }: { $does }

apparatus-does-mortar = grinds herbs into a Paste; with an oil, an Ointment; with pure alcohol, a Tincture. Only ever the first step.
apparatus-does-retort = infuses what comes before it in up to 500 ml of waters, oils, drinks or pure alcohol; a solid (Salt, Sulphur, Mercury, a vegetable) leans or changes its effects.
apparatus-does-alembic = distils a liquid down, fed a drink or pure alcohol: the stronger the drink, the more it reduces; drinks alone come over as pure alcohol, Salt Water leaves Salt.
apparatus-does-crucible = calcines what comes before it into a Powder, at three quarters of its strength, driving off its liquid.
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
spell-effect-void = Void: reverses every effect after it in its step; a second Void puts them back.
spell-effect-unchanged = { $name }: { $does }. Void has no effect on it.

spell-does-fire = harms by fire, dries the wet, and lights a fireplace with kindling in its basket; with Water in the same step, scalding steam
spell-does-cold = harms by cold
spell-does-water = soaks creatures and puts out campfires and fires
spell-does-ice = chills creatures, slowing them, and freezes water round where it lands to walk on
spell-does-air = knocks creatures away from where the where came from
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
