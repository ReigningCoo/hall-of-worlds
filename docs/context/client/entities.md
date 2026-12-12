# client: entities

Others on the map: mobs and other players, as tokens, for as long as the server says they can be seen. Also keeps the player's own token showing their kind of creature.

## Files

- `crates/client/src/entities/mod.rs`: `EntitiesPlugin`, `Others` (id to token), `read_server` (keeps whether the server's positions are in units, by the map messages in the order they come), `show_own_kind`, `picture`, `picture_size`. Unit tests.
- `crates/client/src/entities/moving.rs`: `Goal` (where another is going and how fast), `placed` (a position in the map's measure as a cell and an exact `SmoothPosition`), `stretch` (a `protocol::Stretch` as a `Goal` at its own speed), `show_moving`, `glide`.
- `crates/client/src/entities/morph.rs`: `Morphing` (a token changing from one body into another: the steps' models, then its new one), `Drawing::morph`, `play_morphs`, `SeenLooks` (how another creature was last seen to look).
- `crates/client/src/entities/mod.rs` also puts a `common::StaffMark` on another player seen with `EntityLook::mark`, a `common::Occupied` on a named mob (`EntityLook::title`'s occupation) with `common::Clickable`, so a click or tap talks to them (`talk`'s `inn/`), and a `common::LightSource` (`EntityLook::light` cells, `common::LANTERN_COLOUR`) on anyone seen with more light than `shared::dungeon::CARRIED_LIGHT` (0): a burning lantern, re-sent through `EntitySeen` when it changes, so others see by it too. Another player seen sneaking gets `common::Sneaks` (`EntityLook::sneaking`), put on and taken off by `ServerMessage::Sneaking(Some(id), _)` without drawing them afresh; `animation` crouches them.
- `crates/client/src/entities/boss_look.rs`: `SeenBoss` (a quest boss's `EntityLook::boss`), `show_bosses` (its `common::HoverName` as its story name in the player's language, "Grukk the Foul", and a `common::TokenGlow` in its tier's `quality_colour`; owner).
- `crates/client/src/entities/hover_name.rs`: `hover_name` (the `common::HoverName` each other gets: another player's character name from `EntityLook::name`, else a named mob's `EntityLook::title` in the player's language (`common::Wording`: "Mara Tull, cook"), else the kind's).
- `crates/client/src/entities/dressed.rs`: `Drawing` (`item_art::CreatureModels` and the assets it builds into), `dressed` (a `common::TokenModel` of a kind at a stage of its life wearing these in its own colours, from `item_art::character_look_at` with `EntityLook::stage` (the player's own always grown), built once a look), `show_own_dress` (the player's own token, from `inventory::Carried` and `character::CharacterSheet`, whenever what is worn or how they look changes).
- `crates/client/src/entities/pictures.rs`: `picture` (each kind's tile, shown until its model is set), `picture_size`.
- `crates/client/src/entities/health_bars.rs`: `SeenHealth` (what the player's blows and Heals, and others' blows seen, left others, per mille, from `Landed::Hit`, `Landed::Healed` and `Harmed`), `take_health`, `refilled_share` (refilled here as Health refills, after `CALM_AFTER`, as nobody says again), `under_token` (a bar's place under a token, as wide as its base, by projecting it through `view3d::ViewCamera`), `show_health_bars` (`PostUpdate`, after transforms and before `UiSystems::Layout`, which Bevy doesn't order against them, so the bars never show a frame late: a red bar under every token in sight whose owner isn't at full Health, the player's from `common::OwnVitals`; owner, 2026-11-07).
- `crates/client/src/entities/flash.rs`: `harmed` (who a message says was harmed: `AbilityLanded` with a `Hit` doing harm, at the player or their target, or `Harmed`), `was_critical` (a `Hit` or `Harmed` marked critical), `flash_harmed` (puts `view3d::TokenFlash::at` the place struck on their token, `None` for spells, marked critical for the shake; owner, 2026-11-07, places 2026-11-29).
- `crates/client/src/entities/wind_up_bars.rs`: `SeenWindUps` (others' wind-ups aimed at the player, from `AbilityStarted` with `target: None`: others' aimed elsewhere arrive too since animation plan PR 3, and get no bar), `take_wind_ups`, `show_wind_up_bars` (a gold bar filling under the health bar for another's wind-up of a second or more aimed at the player (owner, 2026-11-28); the player's own are `abilities`' bars on `progress`'s stack; attacks are quicker, so show none). Changing clothes is `progress`'s bar now (`inventory`).

## Public API

- `EntitiesPlugin`.

## Depends on

- `common` (`HoverName`, `StaffMark`, `GameView`, `Icon`, `MapPosition`, `SmoothPosition`, `Token`, `TokenSize`, `TokenModel`, `ModelMaterial`), `connection` (`FromServer`), `inventory` (`Carried`), `character` (`CharacterSheet`), `player` (`Player`, `PlayerSystems`), `view3d` (`ClickedToken`, `View3dSystems`, `TokenFlash`), `item_art` (`CreatureModels`, `character_look_at`, `morph_look`, `MORPH_STEPS`), `shared::creature`, `shared::id`, `shared::protocol`.

## Used by

- Through `common::Other`: `inventory`.

## Notes

- `EnterLevel`, `OnWorldMap`, `Teleported` and `Welcome` forget everyone, as the server's `Client::changed_map` does, and it says again who is there.
- Others glide along the stretches the server sends (`ServerMessage::Moves`, in units on levels, timed in ticks) at each stretch's own speed (an ordinary walking pace when first seen), and jump if `TOO_FAR_BEHIND`. `MapPosition` is the cell they are in; `SmoothPosition` exactly where; `SpotPosition` where the server has them (the stretch's end, units on levels), which `player` walks round. Their tokens' bases are drawn to their kind's size (`Token::base`). They have the same tokens as anything else, so `view3d` and the views draw them and hide them where nobody can see.
- Every kind (all have a body layout) shows a 3D model of its body in its own colours, standing on its token in place of its tile (`common::TokenModel`, owner 2026-11-12), bare or dressed in whatever is drawn (armour, footwear, underclothes): mobs and other players from `EntityLook::worn`, the player from their own inventory (owner's choice: the body is ungendered, so it looks right bare). Animals (horse, cattle, wolf, chicken) are bare and taurs (centaur, drider, scorpion man) dressed, both side on until facing comes. Models are at real size, one scale for all (a giant nearly three times a person). Building one is quick and done at once, with no waiting as pictures had; a look is built once and kept. A changed outfit, or an animal grown into its next stage of life, is told as a new `EntitySeen`.
- Tiles (the Gervais set) are only seen until a kind's picture is drawn (a picture is blank until then, as `item_art` gives it); a centaur uses the human tile. A token's colour is how it feels about this player (`EntityLook::feeling`), told when it comes into sight and again when it changes. `common::Other` is on each token.
- Others can't be clicked (dev tools act on the target instead: the debug menu's Examine Mob), but they can be hovered: `hover` names them. Other players never can be: their `feeling` is `None`.
- A change of kind (the player's own, or another seen again as another kind) is shown as a morph (owner, 2026-11-06): `MORPH_STEPS - 1` bare models of the body blending into the new one, all built at once, each shown for an eighth of a second, then the new dressed model. Worn things vanish for the change and come back on the new body. A change of outfit while it plays only changes what it ends on.
- Corpses aren't others: `butcher` draws them (the model lying on its side, no base, not `common::Other`, so never targeted), from `ButcherNews::Corpses`, after `EntityGone { died: true }` takes the living token away.
- Facing (`facing.rs`, PR 9): each one seen gets `common::Facing` from `EntityLook::heading`; `read_turns` turns it the way each `Stretch` goes and as `ServerMessage::Turned` says. Only those in the player's cone are sent, so others vanish as the player turns away.
