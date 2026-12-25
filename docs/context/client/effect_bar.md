# client: effect_bar

The bar of timed effects at the top middle of the window: an icon for each effect on the character that has an end (eating, a herb eaten raw, poison, the debug menu's Bonus), its shade growing down from the top as it runs out, and a `hover` popup saying what it does and when it ends. Effects for good (`end: None`, as worn ones would be) never show. Not the effects' rules (`shared::bonus`) nor the bonuses' wording (`common::bonus_line`, shared with `item_popup`). Native and web.

## Files

- `crates/client/src/effect_bar/mod.rs`: `EffectBarPlugin`, the module list.
- `common::ServerTick` (in `common/action_tick.rs`, kept here by `take_clock`; also read by `abilities` for drinking's cooldowns): the tick the server last said in `ServerMessage::Clock`, and when by `Time`; `now(elapsed)` counts on at `energy::ACTION_TICKS_PER_SECOND`, never back.
- `effect_bar/looks.rs`: `listed` (the sheet's effects, then those coming later it was sent (only recognised ones), earliest first, one per source), `timed` (effects with an end not yet reached), `is_harmful` (drains, or less of anything), `colour` (calm blue-green; sickly yellow-green when harmful), `icon_path` (every food `delapouite/eating`, fruit too, a fruit's effects `lorc/shiny-apple`, a vegetable's `delapouite/carrot`, a fungus's food effects and the ink cap's window `lorc/mushroom` and its poison `lorc/spotted-mushroom`, a raw herb `delapouite/herbs-bundle`, ointment `delapouite/covered-jar`, a Darkvision potion `delapouite/night-vision` (other potions `lorc/fizzing-flask`), Poison `lorc/poison-bottle`, Dev `lorc/magic-swirl`, juice, cordial and drink `delapouite/drinking`, drinking's stages `lorc/wine-glass` (tipsy), `lorc/beer-stein` (drunk), `delapouite/beer-bottle` (very drunk), `delapouite/knocked-out-stars` (collapsed), `lorc/vomiting` (poisoned), `lorc/brain-freeze` (hangover), a spell's wet `lorc/drop` and chill `lorc/snowflake-1` (magic plan PR 11; harmful by `spell::Aim`, and their popups say what they do, `effect-spell-does`, when they have no bonus lines), and PR 12's as their skills' icons: paralysis `delapouite/stone-pile`, Stoneskin `lorc/stone-block`, poison `lorc/poison-bottle`, Curse `lorc/cursed-star`, Illusion `delapouite/invisible`, Warding `lorc/magic-shield` (`spell_icon`); listed in `xtask/icons.txt`), `gone` (0 at its start, 1 at its end).
- A coated weapon's poison (ranged weapons plan PR 8, `Source::Coated(wound)`): draining `lorc/dripping-blade`, weakening `lorc/dripping-knife`, named by `effect-coated` ("Poisoned wound", "Weakened by poison"); only mobs get them for now.
- Bleeding (combat feedback plan PR 5, `Source::Bleeding`): `lorc/bleeding-wound`, named by `effect-bleeding` ("Bleeding") with `effect-bleeding-does` ("Loses Health every second") as its only line, harmful.
- Held by a gaze (`Source::Gazed`, bestiary PR 16): `lorc/third-eye`, `effect-gazed` ("Held by a gaze") with `effect-gazed-does` ("Held still"), harmful.
- A pilum stuck in the shield (shields plan PR 4, `Source::ShieldPierced`): `lorc/broken-shield`, named by `effect-shield-pierced` ("Shield pierced"), harmful.
- Entangling (ranged weapons plan PR 7, `Source::Entangled(tangle)`): tripped `lorc/bolas`, slowed `delapouite/hunting-bolas`, netted `lorc/fishing-net`, lassoed `delapouite/lasso`, constricted `delapouite/snake-spiral` (a python's coils), all harmful; named by `effect-tangle`, and the holds' popups say what they do (`effect-tangle-does`).
- Spells' lasting effects of magic plan PR 13 (Haste, Slow, Blessing, Weakness, Light, Darkness, Calm, Fear, Levitate, a Teleport ready, held in place) have their own icons (`looks.rs`) and words (`effect.ftl`'s `effect-spell`, `effect-spell-does`).
- `effect_bar/bar.rs`: `EFFECT_BAR` (markup: a row as wide as its icons, 12 down in the middle of `dom::top_strip()`, holding a `canvas`; no `<form>` round it), `spawn_bar`, `bind_canvas`, `draw_icons` (draws them again whenever the effects showing change, at an action bar slot's size, by `spawn_effect_icon`).
- `effect_bar/icon.rs` (groups plan PR 3): `spawn_effect_icon` (one effect's icon of any size, wherever a list of effects is drawn: its frame in the effect's colour, edge and inset by size, `EffectIcon(effect)` on the `Solid` frame, an `EffectShade` keeping the effect and size), `show_shades` (every shade, `gone` of its height from the top, by the effect it keeps: no list needed), `EffectIcon`.
- `effect_bar/words.rs`: `name` ("Eating: Bread", "Eating: Apple" for a fruit and the fruit's name for its effects, by `fruit::Fruits::by_tag`, the same for a vegetable by `vegetable::Vegetables::by_tag` and a fungus by `fungus::Fungi::by_tag` named as the character knows it (`common::fungus_name`: "Unknown mushroom", "Looks like X"), "Poisoned", "Poisoned: Death cap" (or "Poisoned: Unknown mushroom") for a fungus's poison, "Common ink cap: alcohol makes you ill", "Dev Bonus", "Drink", drinking's stage: "Tipsy", "Drunk", "Very drunk", "Collapsed", "Alcohol poisoning", "Hangover"), `bonus_lines`, `ends_early` ("Ends if you move or are hurt"), `ends_in` ("Ends in 12 s", "Ends in 4 min 30 s", rounded up; "Starts in 40 s" before one coming later starts), through `effect.ftl`.
- `effect_bar/popup.rs`: `EFFECT_POPUP` (`popup hover`: `name`, `bonuses`, `ends`, `left`), `EffectPopup` (the icon entity it is open on and the one rested on), `forget_closed`, `follow_pointer` (opens after `REST`, 0.15 s, on any `EffectIcon` found by `dom::Hit`, the bar's or a group member's, from the effect the icon keeps, in place of one not locked; keeps it open through `dom::KeptOpen`; fungi named as the player knows them), `count_down` (the time left, once a second; closes it when its effect ends or its icon goes, as when drawn again).

## Public API

- `EffectBarPlugin`.
- `spawn_effect_icon(row, effect, size, assets)`: an effect's icon with its shade and popup, for any list of effects (`group`'s members down the left). `timed(effects, now)`: those with an end not yet reached, as the bar shows.

## Depends on

- `character` (`CharacterSheet`: its `effects`), `connection` (`FromServer`: `Clock`), `common` (`Wording`, `amount_of`, `bonus_line`, `written`), `dom` (`Template`, `document`, `top_strip`, `Solid`, `Hit`, `KeptOpen`, `Popup`, `Dom`, `UiEvent`, `HeldObject`, `BuildDocuments`, `ClosePopups`), `widgets` (`ABILITY`, `ITEM_EDGE`, `spawn_outlined_icon`, `UiId`), `shared::bonus`, `shared::alcohol` (`Stage`), `shared::lang`.

## Used by

- `group` (members' effects down the left: `spawn_effect_icon`, `timed`). `progress`'s bars stack below it (72 down), and `notices` below them.

## Notes

- The client has no action clock of its own: the server sends `Clock { tick }` after every `Sheet`, and `ServerTick` counts on from it by `Time` (virtual), which stops while single player is paused, as the server's clock does. Nothing shows before the first `Clock`.
- An icon goes at its end by the client's tick, or at once when a `Sheet` comes without it (moving or being hurt ended it, or another food took its place: one food counts at a time).
- Only the icons take the pointer (the row is only as wide as they are, and has no `<form>` round it: an element takes the pointer over its whole box, and a form there is as wide as the window), so the rest of the top of the map is never covered.
