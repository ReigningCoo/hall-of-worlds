# Blunt weapons: plan

The owner's plan for blunt weapons (2026-12-01), from the reviewed research (`research-blunt-weapons.md`): a `shared::blunt` module beside `blade` and `ranged`, holding only fully blunt weapons (a rigid head over 10% cut goes in `blade`; whips stay blunt whatever their split). It fills the skill tree's empty Club, Mace, Hammer, Flail, Staff and Whip branches.

## Families (one `blunt::Family` and one `ItemKind` each)

| Family | Kind | Skill | What | Tools as rows |
| --- | --- | --- | --- | --- |
| Club | Club | melee/club | Clubs, truncheon, shillelagh, kanabō, knobkerrie, rungu, waddy, patu, throwing club, blackjack, cosh, sap | Crowbar |
| Mace | Mace | melee/mace | Flanged, morning star, gada, pernach, bulawa, goedendag, plançon, aklys | |
| Hammer | Hammer | melee/hammer | War hammer, horseman's pick, obuch, sagaris, maul, ōtsuchi, Lucerne hammer, bec de corbin | Hammer, mallet, sledgehammer, pickaxe, splitting maul |
| Flail | Flail | melee/flail | Flail, military flail, kisten, nunchaku, two- and three-section staves, chigiriki | Threshing flail |
| Chain | ChainWeapon | melee/chain (new) | Meteor hammer, rope dart, kusari-fundo, surujin, slungshot | |
| Staff | Staff | melee/staff | Quarterstaff, bō, jō, hanbō, gun, lathi, makila, walking stick, singlestick, naboot, eku | Shovel |
| Stick | FightingStick | melee/stick (new) | Baston, tonfa, jitte, sai, tanbō, tekkan, war fan, yawara, kubotan | |
| Whip | Whip | melee/whip | Whip, bullwhip, stockwhip, sjambok, knout, nagaika, scourge, cat o' nine tails, chain whip, riding crop, quirt | |
| Fist | Knuckles | unarmed/<kind> | Brass knuckles, cestus, tekkō, vajra-mushti | |

Moved to `blade` as rows: the macuahuitl (a sword), the kusarigama, the gunstock war club's bladed form and the sagaris's axe form (axes), the vajra-mushti's war form (a knife).

## PRs

1. **`shared::blunt` and the items** (built): the module, nine kinds, `ItemForm::Blunt`, Give Item, the bladed rows; placeholder pictures.
2. **Combat** (built: `shared: combat`'s `WeaponType`, `weapon_blunt.rs`; `shared: skill`): `Weapon` by weapon type (blade or blunt family), `Split::of_blunt` from `BluntForm::shares`, the skill tree's blunt leaves (Chain and Stick added; the old placeholder leaves are all weapons' names, so no `skill/old.rs` mappings were needed), two-handed in `wear.rs`, coatable when it stabs, value's main material, whips reaching their lash plus reach (at most 3 m), `cargo xtask fight` with a mace and a staff.
3. **Knuckledusters** (built: `shared: combat`'s `Weapon::is_bare` and `is_unarmed`): held on the hand, punching by the Unarmed skill and Defence, never swapped for the kind's natural attacks, the blow counting the edge, quality and metal as any weapon's and its split (spiked: some stab); two dual wielded; their quality raising the Unarmed node; `cargo xtask fight` with brass knuckles.
4. **Throwing clubs move from `ranged`** (built: `shared: ranged`'s `thrown_blunt`, `Launcher::Blunt`; `item/saved_club.rs`): one item swung with Attack and thrown with Ranged Attack (the club's timing, accuracy and skill), the aklys (3 m strap) and rope dart on their cords, pulled back; saved throwing clubs loading as blunt clubs keeping their wood; the ranged Club family left with throwing sticks (kylie, valari), its wiki page Throwing sticks.
5. **Models** (built: `client: item_art`'s `blunt.rs`, `blunt/`): blunt models by build from `ranged`'s model kit, heads and club ends a third larger than life; held on creature models (`held.rs`), shown to others without their hidden part (`ItemForm::as_seen`); Item Pictures' Weapons page has a row per blunt family. The macuahuitl (a blade row) still draws with a metal blade.
6. **Gear and shops** (after 2, built): shops' maces, hammers, clubs, staves and tools (`shop::give_stock_form`: a blacksmith's blunt weapons are tools, `blunt::tool_names`, no other shop's), mobs' gear (`mob/gear.rs`, fitted by `give_blunt_within`), quest prizes (`PRIZE_KINDS`). No guards yet to carry truncheons; quest finds stay daggers and keepsakes (owner's).
7. **Quiet and loud blows** (built: `shared: noise`'s `Loudness`, `Noise::blow`; `combat::Weapon::loudness`): a blow wound up heard by its weapon (`Loudness::blow_cells`: Silent 1 cell (cosh, blackjack, sap, slungshot and other cords), Quiet 4 (wood, bone, leather), Ordinary 8 (metal heads, blades, bare hands and natural weapons, as every blow was), Loud 16 (a whip's crack)); the server's `made_here` takes each swing's (`Act::loudness`), players' and mobs' alike. The sneaking eye only weighs footsteps, so it is unchanged.
8. **Chains and whips ensnaring** (built: `shared: blunt`'s `ensnare.rs`, the server's `connections/combat/ensnare.rs`): a player's melee blow with a chain or cord weapon, a chain whip or a three-section staff always, and any other whip by a chance with its skill (10% to 50%), trips or slows the mob as bolas do (`ranged::bolas`), not again while it is still entangled. Mobs' blows don't ensnare, and players can't be entangled yet; the rope dart and meteor hammer were already pulled back after a throw (PR 4), with no held pull on a hit.
9. **Hidden parts** (built: `shared: combat`'s `hidden.rs`, `Weapon::hidden`, `Critical::Hidden`, the server's `Fight::critical`, `client: item_popup`'s note): from 25% weapon skill, aim's weakest place when the hidden type gets more through, a first-time `Critical::Hidden` per fight. The chigiriki's hidden chain strikes blunt like its weight in sight, so it never comes up (left for the owner).
10. **Wiki** (built: `xtask wiki`'s `blunt_*.rs`, `shared: blunt`'s `named_weapons` and `generic_names`): `docs/blunt-weapons/`, the Blunt weapons page (names, blows, noise, ensnaring, thrown clubs, hidden parts in general, tools) and a page per family (plain names, named weapons with lengths and lines, tools marked) and per named weapon (lengths by build, hands, head, top, back, join, materials, blows' split, noise, skill, ensnaring, thrown, weight, cells), facts from 200 commissioned at ordinary size, pictures in `docs/assets/blunt-weapons/` without hidden parts; no line or page names a weapon's hidden part (a test checks). Lines in Fighting and Items; Items' menu renumbered (Blunt weapons 11).

## Defaults used (open questions)

Hidden parts' minimum skill 25%; the cestus held like the other knuckledusters; chain weapons with no handle on their own Chain skill; tools as rows of the family they fight like.
