# client: progress

Progress bars: the one standard way for any module to show something taking a while ("Changing clothes", "Picking Sage"). Bars stack downward from the top middle, under the bar of timed effects (`effect_bar`), each with words over it saying what is being done; `notices` moves below them. A finished bar fades out over a second and goes, and those below slide up (owner, 2026-11-28). Not what anything takes or why: modules ask for bars through `common`, so none depends on another. Others' wind-ups aimed at the player stay under their tokens (`entities`). Native and web.

## Files

- `crates/client/src/progress/mod.rs`: `ProgressPlugin` (`PostUpdate`: `take_asks`, `show_bars` before `dom::BuildDocuments`; `fade_bars` after it).
- `progress/bars.rs`: `Bar` (key, its document and id, words, `ProgressFill`, when it began to go, where its top shows, what was last set), `Bar::share`, `Bars` (top first; `take`: opening at the bottom, or changing one open in its place and bringing it back if fading; filling; finishing (full, then fading); calling off (fading as it is)), `take_asks`.
- `progress/markup.rs`: `PROGRESS` (one document a bar, `progress#<id>/row` and `/bar`: a row across the window, `inert` and hidden until placed, holding a `progress` 280 × 24 with its words), `TOP` (72, under the effect bar), `HEIGHT`, `STRIDE`, `BELOW`, `id_of`, `spawn_bar` (on `dom::top_strip()`, `DocumentOf` a stand-in id a bar).
- `progress/show.rs`: `show_bars` (timed bars finishing once full, faded ones despawned, each bar's `top`, `value` and words set through `Dom` only when changed, `ProgressStack`), `place_of`, `stack_of`, `slid` (easing towards its place, `SLIDE`), `FADE` (1 s).
- `progress/fade.rs`: `fade_bars` (markup and Bevy's interface have no opacity: every `BackgroundColor` and `TextColor` in a going bar's document is scaled from its own colour, kept in `Unfaded`), `alpha`.
- `progress/debug_api.rs` (debug API only): `client.progress`.

## Public API

In `common` (`common/progress.rs`), so no module depends on this one:

- `ProgressAsk` (message): `Open { key, text, fill }` (`ProgressAsk::open(key, text, fill)`), `Fill { key, share }`, `Finish(key)`, `Cancel(key)`. A key is any words its owner chooses (`"dressing"`); one bar a key.
- `ProgressFill`: `Timed { started, ends }` (`Time` seconds, so it stops while single player is paused; `ProgressFill::timed(now, seconds)`), filling and finishing by itself; or `Share(0 to 1)`, until finished.
- `ProgressStack` (resource): the room the bars take under the effect bar as shown now, sliding too (0 with none), for `notices`.
- `ProgressPlugin`.

## Depends on

- `common` (`ProgressAsk`, `ProgressFill`, `ProgressStack`), `dom` (`Template`, `document`, `top_strip`, `DocumentOf`, `Dom`, `BuildDocuments`), `widgets` (`UiId`; `progress`'s own bar underneath).

## Used by

- `inventory` (`dressing_bar.rs`: "Changing clothes" while putting on or taking off keeps the player a second or more), `notices` (`ProgressStack`: its row goes below the bars), `abilities` (`cast_bar.rs`: "Casting Ball of Fire" through the wind-up and every step; `wind_up_bar.rs`: the player's own long wind-ups), `dungeon_map` (`herbs/pick_bar.rs`: "Picking Sage"). `butcher` (`bar.rs`: "Butchering Wolf Pelt" while a part is taken from a corpse). `ground` (`placing.rs`: "Setting the shield down", "Taking the shield up").

## Notes

- Each bar is its own document placed by its row's `top`, so it can slide; a stack of copies in one document couldn't lose one from the middle.
- Bars take no pointer (`inert`), by mouse or finger alike: nothing on them to press, and the map under them still takes clicks and taps.
- A bar whose owner opens it again (more clothes changed while waiting) keeps its place.
