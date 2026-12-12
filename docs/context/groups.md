# Groups plan

Groups (the owner's name for parties): a leader invites players, who allow or deny it in a requester; members are listed down the left of the screen with picture, Health, Mana and effects; a Group panel (G) and `/group` commands manage it; group chat; spells, The Way Inn and quest dungeons treat the group as one; members show on the minimap. 6 PRs.

## Owner's decisions (2026-12-11)

- Called **group**, not party, everywhere (code, words, commands).
- `/group` alone opens the Group panel. `/group invite <name>`, `/group remove <name>`, `/group promote <name>` are the leader's only; `/group leave` for anyone; `/group chat [<words>]` opens the Group chat tab, and sends the words there if given.
- The leader is whoever invited first once someone accepted (players only, no NPCs). Promote makes another member leader, who can then invite, remove and promote.
- Invites pop up a requester (Allow / Deny), like a trade asked of you.
- At most **6** in a group by default, set per server (`HOW_GROUP_SIZE`, at least 2). **Pending invites count towards it.**
- Pending invites are listed in the Group panel and the leader can **cancel** one (`/group cancel <name>` too).
- Logging out keeps you in the group, greyed (no bars); a leader logging out hands leadership to the next member online; the group ends when no member is online or the server restarts (kept in memory only).
- **G** opens the Group panel (the Grimoire keeps P); rebindable.
- Also in scope: spells' Friend = group members only; a shared Way Inn instance and quest dungeons; minimap dots.

## Claude's choices (owner may change)

- Leaving or being removed with only one member left and nobody invited ends the group. Someone in a group (a group of one with invites pending counts) can't be invited ("already in a group"). An unanswered invite lapses after 60 s or when either side logs out; one pending invite per invitee. Inviting while having an invite waiting drops that invite (you lead your own group now).
- Promote only to a member online.
- Members are reachable anywhere (any planet, the Hall, the inn): vitals and effects always shown; dots only when on the same level or world map.
- Picture: the square `Look::Character` picture (as tokens use), about 48 px.
- `/g <words>` as a short form of `/group chat <words>`; `/group kick` as `/group remove`.

## PRs

1. **Shared rules and the server** (built): `shared::group`, `/group` and `/g` parsed by `shared::chat` (`GroupCommand`), `ChatAsk::Group` and `ChatKind::Group`; the server's `connections/group` (asks done after messages, the leader's actions, invites counting towards `HOW_GROUP_SIZE`, lapsing after 60 s, logging out greyed with the leader handed on, the group ending), members' `Vitals` and `GroupNews::Effects`, group chat to the members online. 
2. **The client's group, commands and panel** (built): `client: group` (`GroupPlugin`, `common::OwnGroup`, as `common::Group` is Settings' groups of keys), `/group` subcommands and their completion, the Group chat tab, the invite requester, the Group panel (G, a Group button after Chat): Invite row, members with Remove and Promote, pending invites with Cancel, "3 / 6", Leave; refusals and the group ending said in chat.
3. **Members down the left** (built): `client: group`'s `members.rs`, `entries.rs`, `bars.rs`: name, picture (48 px `Look::Character`), Health over Mana bars refilled locally, 18 px effect icons (`effect_bar`'s `spawn_effect_icon`: icons, shades and popups for any effect list), greyed offline, a click or tap targets them.
4. **Spells' friends and The Way Inn** (built): the server's `connections/group/mates.rs` notes each client's group mates every tick (`Client::in_group_with`); `cast/creatures.rs` makes other players Friend only when in the caster's group, else Neutral (spells still never take a player below 1 Health); `sites/inn/moving.rs`'s `instance_for` joins a mate's instance with room.
5. **Shared quest dungeons** (built): going into a quest's dungeon joins a copy a group mate is inside (the server's `quests/dungeon_share.rs`); a kill there counts for every mate on that level holding the quest; a copy is never reset or forgotten while anyone is inside. Each member's own hour and partial counts still go by their own coming out (`quests.md`).
6. **Minimap dots** (built): `GroupNews::Where` for members on the same level or world map (the server's `connections/group/whereabouts.rs`, moves 4 times a second), kept in `common::OwnGroup::places`, drawn by `client: minimap`'s `group_dots.rs` as purple dots over others' (Claude's choice of colour), or arrowheads at the edge when off the map, on the minimap and full map.
