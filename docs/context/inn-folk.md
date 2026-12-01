# The Way Inn's folk: plan

Owner's request and decisions (2026-11-30). The Way Inn (`docs/context/the-way-inn.md`, all built) was empty: nobody lived in it. The owner wants it lived in: patrons of every playable race at the tables, moving between seats, coming and going through the entrance; cooks, bar staff, waiters and cleaners in uniform; and the innkeeper, Garrick Miller, who also welcomes new characters in their bedroom.

## Owner's decisions

1. Patrons "sit (stand)": they stand on a seat facing its table, no seated pose yet.
2. **About 7 patrons per 10 seats** (private rooms, booths, bar stools and armchairs included).
3. Talking: every few seconds one at a table becomes the speaker and the others turn to face them; nothing drawn.
4. 1–2 times a minute one patron (at random) moves to another free seat; every couple of minutes one leaves by the entrance door (gone), and a new one comes in that door before the next leaves.
5. Doors are opened and closed by NPCs passing through them.
6. Staff wear clothing only (no armour), one uniform per role.
7. Cleaners collect dropped items **and virtual mess** (crumbs, spills drawn on the floor, not items) left by patrons.
8. All food and drink virtual. Anyone going upstairs vanishes at the stairs and comes back later; nobody does anything on other floors (except Garrick's welcome, below).
9. Garrick Miller: human, bearded, Legendary but simple clothing; wanders, stops staff and sometimes patrons to talk. A new character starts in their own bedroom with Garrick there; the Way Inn note becomes **a dialog in his voice**, titled with his name; when it is closed he walks out and down the stairs, vanishing (the instance's own Garrick carries on downstairs).

## PRs

1 → 2 → {3, 4 independent}.

1. **Patrons** (built): `shared::inn::seats` (every ground floor seat and the table it belongs to), the server's `sites/inn/folk/` (patrons of every playable kind in plain clothes, 7 to every 10 seats from an instance's opening, talking, moving seats, coming in and leaving by the entrance, upstairs trips), inn folk closing doors behind them, `sites::mob_opened` using the inn's own doors.
2. **Staff** (built): cooks, bar staff and waiters in uniforms per role (clothing only, a fixed seed and dye); names and roles for mobs in `EntityLook` (protocol bumped, the client's hover); cooks at their stations, bar staff behind the bar going to the racks, waiters taking virtual orders table → kitchen door → bar → table. Counts (tunable): 3 cooks, 2 bar staff, 4 waiters.
3. **Cleaners and mess** (built; independent): patrons sometimes leave a mess mark when leaving a seat, kept per instance and sent to the level, drawn as a decal; 2 cleaners clear marks and dropped bags (`litter.rs`'s clearing kept as a fallback), and now and then go upstairs (vanishing) when no player is up there.
4. **Garrick Miller and the welcome** (independent): one per instance wandering and stopping staff and patrons; new characters start in their tier-1 own room with a personal Garrick seen only by them, the Way Inn dialog in his voice, then he walks to the stairs and vanishes; `docs/the-way-inn.md`.

## Left for later

- A seated pose (bending the finished model by bone tags), so "sit (stand)" becomes sitting.
- Real food and drink served once trade and cooking by NPCs exist; talking to staff or Garrick.
- Closing doors for other mobs.

## Settled in PR 1 (Claude's choices)

- A seat is a chair or a bench's cell; it belongs to what it faces within 2 cells (a table, games table or standing barrel; a bar stool to the run of counter in front of it, so a 3-long run is one group; an armchair to its fire). 198 seats at 54 tables, 138 patrons.
- Patrons are mobs with `Mob::inn` (`InnRole::Patron`, its `Aim`: a seat, out, upstairs), numbered from `INN_NUMBERS` (never kept), friendly to everyone and left out of fighting, hunting, guarding, listening and choosing (`Mob::peaceful`, shared with escortees). The inn minds them before the mobs run (`run_folk`); they walk as mobs going home do, so seated ones are at rest and cost nothing.
- Kinds are rolled from the playable ones (each equally likely), looks, build and gender as `mob::spawn_at`'s from a seed per world and instance; clothes are a shirt, trousers (skirts for most women), a tunic and shoes, a belt 40% and a hat 20%, no coins.
- On opening, tables are filled whole in a rolled order. A speaker every 3–8 s at a table of 2 or more faces the table, the rest face them. Every 30–60 s one seated patron moves to a free seat at another table; every 60–120 s one comes in (while there are no more than the target, upstairs ones counted) or one leaves, so they alternate; a quarter of those leaving go upstairs for 3–6 minutes instead, coming back down the stairs to a free seat.
- Someone arriving appears in the entrance doorway with the door opened inwards; one leaving is gone once in the doorway, the door shut after them unless a player stands in it. Inn folk close any door behind them once through it, unless someone stands in it (`entities/doors.rs` `close_behind`).
- A seat a player stands on counts as taken; a patron whose seat a player stands on goes to another.

## Settled in PR 2 (Claude's choices)

- Staff are mobs with `InnRole::Staff(Job)` and a `Mob::title` (`mob::MobTitle`: a `story::Person` from a household of their own and an `Occupation`), sent as `EntityLook::title` and shown on hover as "Mara Tull, cook" in the player's language (`talk.ftl`: `occupation-cook`, `-barkeep`, `-waiter`). Kinds are rolled from the playable ones with hands (to open the kitchen door and carry plates); the name's gender follows the mob's.
- Uniforms from one fixed seed, plain cloth in a job's colours: cooks a white shirt, tunic, vest and headcloth, brown trousers; bar staff a white shirt, green vest, black trousers; waiters a white shirt, red doublet, black trousers or (women) skirt; brown shoes where the feet take them.
- Where they stand comes from the furniture (`shared::inn::staff_posts`). Cooks own every other hearth (Range, Stove, Hearth) and every 10–25 s may fetch from another station, a worktable or the stores for 3–6 s. Bar staff split the counter's places between them, each with the racks behind their stretch, serving along it or fetching from a rack. Waiters take the longest-waiting table with someone seated and a free corner, not served in the last 90 s and not the one they served last, go in and out behind the bar by the flap, fetch inside the kitchen door and at the bar's east end, and serve the table; with none, they wait at their place (the bar's end or inside the kitchen door).
- Staff held up for 12 s stop and set off again; after 2 tries a cell next to the stop does, after 4 anywhere does, so two meeting at the flap don't wait for ever.
- Left over: patrons without hands (birdfolk and others) can't open doors, so one sent to a private room's seat while a player watches waits at the door; PR 1's patrons are untouched by this PR (fixed in PR 3).

## Settled in PR 3 (Claude's choices)

- Mess is virtual (`shared::inn::MessMark`: crumbs or a spill on a cell, with a look number), never items. One patron in 2 getting up from its seat, to move or to leave (or go upstairs), leaves a mark on a free floor cell beside the seat in its room (no furniture, no doors or stairs), at most 40 on the floor. Kept with the instance's folk, never saved, and sent whole to everyone on the ground floor when it changes or they arrive (`ServerMessage::InnMess`, protocol 190); the client draws flat flecks in browns, or a puddle of ale, wine or water, seen only where the player sees.
- 2 cleaners (`Job::Cleaner`, "cleaner"), kinds with hands like the other staff, in a natural shirt, blue tunic and headcloth, brown trousers or (women) skirt and brown shoes, wait just inside the brewing room door (`StaffPosts::cleaners`). Each walks to the nearest mark or cell with something lying on it that the other isn't going to, stays 3–6 s and clears it: the mark goes and anything lying on that cell is destroyed, as `litter.rs` does after its two minutes (kept as the fallback).
- Every 3–6 minutes one cleaner walks to the stairs and goes up (vanishing) for 2–4 minutes, only while no player is upstairs in the instance (checked on setting off and on reaching the stairs); it comes back down the stairs once they are clear and carries on. Own rooms are their own sites, so a player in one doesn't count.
- Patrons without hands never get a seat behind a door (the private rooms'), whether filling the tables on opening, coming in, moving or coming back down.
