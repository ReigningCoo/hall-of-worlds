# shared: group

Groups (the owner's name for parties), for both sides: what a client asks (`GroupAsk`) and is told (`GroupNews`), members as told (`Member`), why an ask came to nothing (`GroupRefusal`, worded in `group.ftl`), and the limits. Not keeping groups (the server's `connections/group`) nor showing them (`client: group`). The `/group` and `/g` commands are parsed by `shared::chat` (`GroupCommand`).

## Files

- `crates/shared/src/group.rs`: the `mod` lines and re-exports; `DEFAULT_GROUP_SIZE` (6), `LEAST_GROUP_SIZE` (2), `INVITE_SECONDS` (60), `GroupId(u64)` (numbered by the server while it runs), `group_size(set)` (a server's limit as set: 0 the default, never under 2).
- `group/ask.rs`: `GroupAsk` (`Invite(name)` as typed, `Cancel(id)`, `Answer { by, allow }`, `Remove(id)`, `Promote(id)`, `Leave`); players named by their character's id (`EntityLook::id`).
- `group/member.rs`: `Member { id, name, look: EntityLook, online, hirelings }` (the look for a picture: position 0, `Feeling::None`; `hirelings` with them, each taking a place).
- `group/news.rs`: `GroupNews` (`Members { leader, members, invited: Vec<(Id, String)>, size }`, `Invited { by, name }`, `Uninvited { by }` (the requester goes), `Effects { who, effects }`, `Where { who, spot }` (a mate on the player's own level or world map in the map's measure, `None` once not; groups plan PR 6), `Ended`, `Refused(GroupRefusal)`).
- `group/refusal.rs`: `GroupRefusal` (`NotOnline`, `NotLeader`, `Full { size }`, `InGroup`, `Invited`, `Yourself`, `NoGroup`, `NotMember`, `NoInvite`, `Denied`, `Lapsed`; `key()` in `group.ftl`, `args()`, `SAMPLES`).
- `crates/shared/src/lang/en/group.ftl`: the refusals' words, and `group-ended` (said by the client's chat).

## Public API

Everything above. Messages: `ClientMessage::Group(GroupAsk)`, `ServerMessage::Group(GroupNews)`; members' Health and Mana as `ServerMessage::Vitals { who: Some(id) }`; group chat as `ChatAsk::Group` and `ChatKind::Group` (`shared::chat`).

## Depends on

- `mob::EntityLook`, `bonus::Effect`, `id::Id`, `spot::Spot`; `lang` in tests.

## Used by

- The server's `connections/group` and `connections/chat`; the client's `chat` (group lines, `/group`, `/g`, refusals said) and `group` (`common::OwnGroup`, the requester, the Group panel).

## Notes

- Pending invites and members' hirelings count towards the limit. The owner's decisions are in `docs/context/design/social.md`.
