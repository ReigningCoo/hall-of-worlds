# client: damage_numbers

Floating numbers (combat feedback plan PR 1): harm and healing rising, drifting and fading over whoever took it, for about a second, while Settings' "Show Damage Numbers" is on. Not the flash (`entities`) nor health bars.

## Files

- `src/damage_numbers/mod.rs`: `DamageNumbersPlugin`; its two systems in `PostUpdate`, after transforms and before UI layout (as health bars).
- `src/damage_numbers/told.rs`: `told`: the number a message tells of (`Told`: over the player or someone else, harm of a `combat::HarmKind` or healing, the amount, critical, own fight or not), from `Landed::Hit`, `Landed::Healed` (own) and `ServerMessage::Harmed` (others'); nothing for no harm.
- `src/damage_numbers/look.rs`: words (`-12`, `+12`, whole points rounded up; bleeding to a tenth, `-0.2`), colours (red blows, blue magic, purple poison, darker blood red bleeding, green healing), sizes (criticals larger, others' fights smaller), brightness (others' fainter), and the motion over `LIFE` (1 s): rising quickly then slowing in its column, drifting outwards on a curve, fading after half, a critical's pop.
- `src/damage_numbers/spawn.rs`: `spawn_numbers`: a `Number` (a point node with the words centred on it, bold for criticals, shadowed) over the token, starting half the model's height over its head (`TokenView::model_anchor`, the model's height in mm × `MODEL_SCALE`); each gets a `Place`. The blow that killed someone too, over their `common::Fallen` token.
- `src/damage_numbers/place.rs`: `Place::free`: which of four columns a number rises in and how far down it starts, so that no two over one creature are on each other (a newer one in a column stays below the older).
- `src/damage_numbers/show.rs`: `show_numbers`: each placed by projecting its point (`ViewCamera`), hidden off screen, faded and popped (`UiTransform`); gone when done, its token gone or the setting off.

## Public API

- `DamageNumbersPlugin`.

## Depends on

- `common`: `Preferences::combat` (`CombatPrefs`), `Other`.
- `connection`: `FromServer`. `player`: `Player`. `view3d`: `TokenView::model_anchor`, `ModelAnchor`, `MODEL_SCALE`, `ViewCamera`.

## Used by

- `lib.rs` only.

## Notes

- The player's own drains (poison draining their Health as a rate) have no number: no message tells them.
