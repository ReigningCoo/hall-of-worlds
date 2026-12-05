# shared: protection

What armour does against blows (weapon damage and armour plan PR 2, `docs/context/combat-armour.md`): how much each piece takes off each damage type, how much of each place it covers, and a blow meeting the layers in turn. Pure rules; not choosing where a blow lands or applying harm (the server's hits, PR 4), nor the pieces' shapes (`shared::armour`).

## Files

- `crates/shared/src/protection.rs`: the module list, re-exports. Tests.
- `protection/reduction.rs`: `Reduction { cut, stab, blunt }` per mille (`of(construction, material, quality)`, `of_type`, `scaled`, `NONE`), `material_share`, `quality_share`, `profile`, `MATERIAL_MOST`, `QUALITY_MOST`.
- `protection/made.rs`: `Piece { location, construction, material, cover, spread }`, `Piece::cover_of(part)`, `pieces(item)` (a set's places by its own pieces; formless kinds taken as padding, mail or steel plate).
- `protection/cover.rs`: `FULL_COVER`, `form_cover(form, location)`: each location's pieces by their shape.
- `protection/cover_limbs.rs`: arms' and legs' cover measured from `Reach::span` and `Cover::span` on a person's frame, by sides, less when open behind (`OPEN_BEHIND`).
- `protection/spread.rs`: `Spread` (Even, Front, `Limb { along, sides, round }`) and `form_spread`: where on its place a piece lies, for a blow on one part (`hit_location`). Tests in `spread_tests.rs`.
- `protection/natural.rs`: `coat_reduction`, `natural_guard` (weapon damage and armour plan PR 6). Tests in `natural_tests.rs`.
- `protection/layers.rs`: `Guard { layer, reduction, cover, item, hardness }` (`item` the worn piece, `None` for a coat; `hardness` by `durability::hardness`, durability plan PR 3), `guards_at(worn, location, attributes)`, `guards_on(worn, part, attributes)`, `through(guards, type, harm, rng)`, `through_met` (the same, with the `combat::Met` it met), `expected_through`.

## Public API

- `Reduction::of`: (material share up to 25% + quality share up to 25%) × the construction's `profile` per type, per mille, so never over 50%. `scaled(factor)`: × a per mille factor (`requirement::effectiveness`, "Working at N%").
- `pieces(item)`: every place an armour item guards with its make there and cover per mille, none for what is not armour (`ItemCategory::Armour`) or places it leaves bare.
- `guards_at(worn, location, attributes)`: the armour over a place, outermost layer first (`Layer` Over, Outer, Middle, Skin), each reduction scaled by how well it works for the wearer's attributes (their own with effects).
- `guards_on(worn, part, attributes)`: the same over one `hit_location::HitPart`, each piece's cover of that part (`Piece::cover_of`): an arm or leg piece by how much of the part's stretch it reaches over (on its sides, `round` when open behind: a vambrace all of the forearm but by the elbow, none of the upper arm), a front-only piece (a breast without a back, a front-only waist piece) all of a front part and none of a rear one, anything else its share of the place.
- `natural_guard(kind, part)`: the kind's own coat (`creature::NaturalArmour`) on that part, if it lies there, as a Skin-layer guard to add after the worn ones (`combat`'s `landing.rs` does); `coat_reduction(coat)` per mille (tough skin 40/30/20 to chitin 200/150/80, fleece best against blunt).
- `through`: each guard met by a roll under its cover takes its share off; missed, the blow goes on. `through_met` also reports each worn piece met with what it took off, and the hardest thing met (durability plan PR 3). `expected_through`: the average, for showing and tests.
- Worn armour keeps less off (durability plan PR 3): each piece's reduction is also scaled by its condition's effectiveness (`Condition::effectiveness`), on the same path as "Working at N%"; broken, nothing.

## Depends on

- `armour` (forms and their parts), `hit_location` (`HitPart`, `Along`, `Facing`), `combat` (`DamageType`), `creature` (`Layer`, `Location`, `CreatureKind`), `body` (`Frame`), `item` (`Item`, `ItemKind`, `ItemCategory`, `Quality`), `item_form`, `material`, `requirement` (`effectiveness`, `item_requirements`), `rng`, `sheet` (`Attributes`).

## Used by

- client `item_popup` (`armour.rs`: figures and cover). `combat`'s `aim.rs` and `landing.rs` (`guards_on`, `expected_through`, `through`): every blow (PR 4).

## Notes

- First guesses, to balance by playing. Materials: adamantine 25%, mithril and dragon scale 24%, steel 20%, iron 16.5%, bronze and hardened leather 15%, linen 13%, leather 10%. Quality: Poor 0, Common 5%, 4% more a step, Artifact 25%.
- Profiles (cut, stab, blunt per mille of that): plate 1000, 950, 800 (fluffed strong, owner; blunt less for shock until injuries exist), mirror 950, 850, 750, plates in cloth 900, 850, 700, laminar 900, 800, 650, mail and plate 900, 750, 600, lamellar 850, 750, 600, splint 850, 700, 600, scale 850, 600, 600, mail 900, 450, 350, ring mail 650, 350, 350, leather 650, 500, 500, woven 600, 500, 500, padding 500, 450, 750.
- Cover: arms and legs measured (a whole harness on both 100%, one side half, open behind ¾); a breast without a back 60%, Samnite discs 30%; helmets by face (open 65% to closed 98%, cheek plates +8%, no back guard −5%), arming caps 70%, coifs 80% of the head and all the neck, a bevored helm's neck 85%; shoulders by kind (pauldrons all, ailettes 30%); waist by piece × 60% front only × 85% opened; foot guards 60%; open gauntlets 75%; neck by kind (bevor 60%).
- Each worn item is one check at its own layer, even where it also takes Middle (a lined cuirass's lining is not a second check). Clothes give nothing. The Toughness bonus by the kg (`bonus`) stays as it was.
- Sizes don't change cover: shares are worked out on a person's frame.
