# shared: grimoire

Mobs' magic as data and rolls (mob combat abilities plan PR 3 of 12, owner's decisions 2026-12-12): the grimoire of named spells mobs may know, magic styles, and one mob's magic rolled from its id. Not casting itself (the server's, PR 4) nor choosing when to cast (the server's `entities/choice/cast/`, PR 5).

## Files

- `crates/shared/src/grimoire.rs`: module list and re-exports. Tests in `grimoire/tests.rs`.
- `grimoire/grimoire.ron`: the built-in spells (27, first guesses), each a player's `spell::Spell` with a key and roles; read by `include_str!`.
- `grimoire/role.rs`: `Role` (HealSelf, HealFriend, Harm, Ward, Bless, Dispel, Weaken, Escape; `ALL`).
- `grimoire/def.rs`: `GrimoireSpell { key, roles, spell }`, `check` (key lower case, digits and `_`; roles, none repeated; `spell::check` with every skill at 100%), `has`, `skills_used` (every effect's and where's skill node).
- `grimoire/table.rs`: `Grimoire`: `built_in`, `built_in_ref`, `read(ron_text)` (each checked, a key twice refused), `merge` (replacing by key, adding new keys), `get`, `iter`, `with_role`, `len`.
- `grimoire/style.rs`: `MagicStyle` (Generalist, Healer, Striker, Warder, Hexer), `ROLLED` weights, `weight(role)` 0 to 10, `likes(roles)` (the best of a spell's roles), `of_kind(kind)` (bestiary plan PR 2: every drider caster a Hexer, every centaur one a Warder; other kinds roll theirs).
- `grimoire/chance.rs`: `CASTER_KINDS` (kobold, goblin, orc, giant, lizardfolk; owner, 2026-12-12; drider and centaur, bestiary plan PR 2), `caster_permille(kind)`: 5‰ a point the Mind row (median plus kind bonus) averages over 70, at most 400‰; 0 for other kinds.
- `grimoire/roles_of.rs` (companions' home plan PR 5): `roles_of(spell, grimoire)` (the grimoire entry's roles for the same design, else `design_roles`), `design_roles(spell)` (read from its outcomes: Heal HealSelf with no where or Self, HealFriend with a where not Self alone; harmful Harm, Weaken for curses, poison, fear and slowing; Warding, Illusion, stoneskin Ward; Blessing, Haste, Levitate, Mana Bless; a lone Void, lifting curses, curing poison Dispel; Teleport Escape).
- `grimoire/from_book.rs` (PR 5): a hireling's spellbook as its magic: `book_of(magic)` (its spells in a `spell::Spellbook`, the first first, automatic names), `MobMagic::from_book(book, style, skills, grimoire)` (every spell `spell::check` passes for those skills, in the book's order, with `roles_of` and the grimoire's key or `book_` and its `SpellKey`; `None` when none). Tests in `grimoire/book_tests.rs`.
- `grimoire/mob_magic.rs`: `MobMagic { style, magic_percent, spells, skills }`, `MobMagic::of(kind, id, grimoire)`, `MobMagic::of_member(member, id, grimoire)` (Bestiary plan PR 3: every member of a band whose variant has `magic` casts, in that style: hedge mages Generalist; else as `of`; the server always asks this way, through its `Mob::magic`), `MobMagic::of_job(kind, (style, role), id, grimoire)` (hireling jobs: always casts in `style`, its first spell one of `role` where it can cast one), `spell(key)`; `LEAST_MAGIC_PERCENT` 5, `MOST_MAGIC_PERCENT` 30.

## Public API

- Everything above. `MobMagic::of` rolls from `Id::seed()` derived "mob magic", in order: casts or not (`caster_permille`), style (`of_kind`, else `ROLLED`: a kind's own style rolls nothing), Magic % (5 to 30, so every where can unlock: Point from about 21%), then the `magic` node at that %, its four branches at half; up to 2 spells plus one a 10%, at most 5, picked without repeats by `likes` among the spells `spell::check` allows for those skills; then every skill a known spell uses at half its Magic % to 10 over. `None` when it doesn't cast or could cast nothing liked.

## Depends on

- `spell` (`Spell`, `Step`, `check`), `skill` (`Skills`, `SkillId`, `set_percent`), `creature` (`CreatureKind::def`), `sheet` (`Row`), `id` (`Id::seed`), `rng`, `ron`, `serde`.

## Used by

- The server: `grimoire.rs` loads the game's grimoire with its mods (`Populations::5`), and `connections/cast/mobs.rs`'s `start_mob_cast` casts a spell by its steps (PR 4); `entities/choice/cast/` chooses when, scoring each spell's roles by `MagicStyle::weight` (PR 5).

## Notes

- Nothing is saved and nothing is sent to clients (but a hireling's spellbook, written once from its rolled magic and then its own, PR 5): a mob's magic is worked out again from its id, so changing the grimoire, a style's weights or the rolls changes existing mobs' magic.
- A server's mods by key (as `behaviour`'s by race): `grimoire/*.ron` in its mods folder, read by the server's `grimoire.rs` with `read` and `merge`.
- `Point` with Self ×2 reads "you and two friends" (`spell`'s rule), so `mend_band` and `bless_band` heal or bless the caster and up to two friends.
- Spells, roles, weights and chances are first guesses for the owner to tune; a test checks every role has at least 2 spells, every style can cast at least 2 at the least Magic %, every spell is known by some mob, and every known spell passes `spell::check` for its mob's skills.
