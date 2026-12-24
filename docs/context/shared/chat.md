# shared: chat

Chat between players, for both sides: reading a typed line, a line's limits, how fast lines may come, the messages (`ChatAsk`, `ChatLine`), where a speaker is for colouring their name, and the server's own lines. Not delivering them (the server's `connections/chat`) nor the panel (`client: chat`).

## Files

- `crates/shared/src/chat.rs`: the module's `mod` lines and re-exports.
- `chat/command.rs`: `Command` (`Say`, `Tell { to, text }`, `Reply`, `Me`, `Claim { code }`, `Trade { with }`, `Group(GroupCommand)`, `Help`, `Unknown(word)`), `parse(line)`: plain words or `/say` `/s` said, `//` a line beginning with `/`, `/tell` `/t` `/w` `/whisper` a name (double quotes round one with spaces) then words, `/r` `/reply`, `/me` `/emote`, `/claim`, `/trade` (the whole rest a name, surrounding quotes off; the client's own, never sent), `/help` `/?`, `/group` and `/g`; commands in any case.
- `chat/group_command.rs`: `GroupCommand` (`Panel` for `/group` alone, `Invite`, `Cancel`, `Remove` (also `kick`), `Promote` with a name as typed, `Leave`, `Chat(words)` for `/group chat` and `/g`); an unknown subcommand is `Command::Unknown("group <word>")`.
- `chat/names.rs`: for completing what is typed (the client's Tab): `COMMANDS` (main names, alphabetical), `Target` (`Player`, `TradePartner`, `Member`, `Invited`) and `target_of(word)` (what a command's first word is), `complete_alone(word)` (needs nothing after it: `/help`, `/group`), `GROUP_SUBCOMMANDS` (alphabetical, not `kick`), `group_target(sub)` (`invite` a player, `remove`/`kick`/`promote` a member, `cancel` someone invited), `group_alone(sub)` (`leave`, `chat`).
- `chat/line.rs`: `ChatAsk` (`Say`, `Me`, `Tell { to, text }`, `Claim(code)`, `Group(text)`; its `Debug` hides the words and code), `ChatKind` (`Say`, `Me`, `TellFrom`, `TellTo`, `System`, `Group`), `Where` (`Same`, `HallOrInn`, `Elsewhere`; `Where::of(planet, hall_or_inn, hearer's planet)`), `ChatLine { kind, name, mark, place, text, args }` (`ChatLine::system`).
- `chat/rate.rs`: `RATE_LINES` (5) in `RATE_SECONDS` (5), `ChatRate` (a token bucket in action ticks: `allow(now)`).
- `chat/system.rs`: `SystemLine` (`UnknownCommand`, `NotOnline { name }`, `TooLong`, `TooFast`, `NotAllowed`, `NotCarried`, `Claimed`, `ClaimGuest`, `NoGroup`; `key()` in `chat.ftl`, `args()`, `SAMPLES`).
- `chat/text.rs`: `MAX_CHAT` (256), `length` (an item or kind written in counting as one character), `fits`, `clean` (control characters and Unicode's line breaks made spaces, characters that turn text round (`turns_text`) left out, trimmed), `swap_items` (each `${item:…}` swapped, the rest kept).
- `lang/en/chat.ftl`: the system lines' words.

## Public API

All of the above. `protocol::ClientMessage::Chat(ChatAsk)` and `ServerMessage::Chat(ChatLine)` carry them.

## Depends on

- `item_text` (pieces, item tokens), `role` (`RoleBadge`), `energy` (`ACTION_TICKS_PER_SECOND`), `id`, `serde`.

## Used by

- `protocol`, the server's `connections/chat`, `client: chat`.

## Notes

- A `System` line's `text` is a message id in `chat.ftl` and `args` its values by name (all text values); the client words it, so the server never renders.
- `Where` is worked out by the server for each hearer: the Hall or the inn wins, then the same planet (the one the speaker came from while in the inn).
- Items in a line are the server's snapshots: their ids are new, made when the line was sent.
