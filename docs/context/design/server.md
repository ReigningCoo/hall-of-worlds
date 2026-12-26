# Server

How a server runs, is reached, knows its players and keeps their characters. The rules it enforces, seeds and map data are in [foundations](foundations.md). See also: [worlds](worlds.md), [social](social.md) (chat, groups), [characters](characters.md) (difficulty, making one), [interface](interface.md).

## Three ways to run it

- **Embedded:** native and phone clients carry the server for single player, on its own thread as its own Bevy app. It saves and stops when the game quits, and the client waits for it.
- **Opened to others ("Online")** (owner): a desktop player can open their own game's server while playing on it.
- **Standalone:** a headless program, normally the Docker image, set up only by environment variables. It also serves the web client.

**Phones and tablets can never host** (owner). The networked side (ports, certificates, router forwarding, provider logins, the web client's files, stats) is a build feature left out of those clients, so it is absent rather than hidden. Single player works there as usual, and they can join networked servers.

**Bevy runs without its default features** here: no rendering, windows, sound or input, so the image is small.

## Staying on time

The server simulates 20 ticks a second.

- A slow frame is made up on the next one, up to 5 seconds of it, so moves the client has walked ahead with don't queue up behind a late clock. A longer stall, such as a sleeping laptop, is lost.
- Its thread runs at above-normal priority, and on Windows is kept from power throttling, so a busy computer doesn't slow single player.
- All its systems run on that one thread. They are a single chain anyway, and an embedded server would otherwise share Bevy's worker threads with the client.
- Frames over 250 ms are logged with where the time went. Look there before blaming a busy computer: the server's own work, such as mobs' distance maps, is the likelier cause. Those are flooded only as far as the mob asking, never over a whole area.

## Worlds and time

A server runs every world its players are in at once (owner). The **home** world, where new characters belong, is always open. Any other opens when someone joins in it and closes, saved, once nobody has been in it for 5 minutes. There is no limit on open worlds but the player limit (owner). Players see, and are told the time of, only their own world, but everyone in the Hall sees each other, whatever world they came from.

- **A character joins in the world their save names.** If it has no save the server can run, they go to the home world. If its save can't be reached, they are refused, as it may be fine.
- **Moving to another world** saves the character, keeps what they know of the one they leave, and welcomes them to the next as if they had just joined, so everything about it comes the usual way.

**One server clock** (owner) counts the real seconds the server has run. Each world's time, in game minutes, is worked out from it by an offset and a rate, normally one game minute a real second. So a world's time can be moved or sped up without touching pings or other worlds, a closed world's time carries on, and server load can't slow it. Time stops only when the server does. The client works time out the same way, kept in step by pings. Developer tools can move time backwards, so anything comparing against a saved time must allow for one in the future.

The **action clock** counts simulation ticks. Fights, effects and playtime go by it. The client is told the tick with each change to its character sheet and counts on by itself.

**Pausing is single player only.** The client asks when the system menu opens, and stops only once told. Only an embedded server that isn't open to others obeys. Pausing stops the clocks, while saving and pings carry on, so anything that goes by game time must go by those clocks.

## Networking

**WebSockets only, on one port** (owner). The server serves the web client's files and the game's socket together, so it works behind Cloudflare or any HTTPS proxy with nothing else opened. One game message is one binary WebSocket message, and reaches the game as the same `Link` single player uses. Clients reconnect by themselves, as the character being played; Character Select shows only if that fails (owner).

Not a replication library (`bevy_replicon`, `lightyear`): our own pushed chunks need the control and simplicity more, though those remain options if replicating creatures gets too complex. Not `ewebsock` either, which could deliver a browser's messages out of order and natively sent only one message each 10 ms.

**Ports.** 24691 is secure and 24690 plain (owner). Few other programs use them, and 469 spells HOW on a phone's keypad. The plain port only says that connections must be secure, unless the server is told it is behind a proxy, when it serves the game too. The secure port can be closed only together with that, as nothing would otherwise protect connections.

**TLS is on by default** (owner). The certificate is one the server makes, the host's own files, or one from Let's Encrypt, with the server's own used until that arrives and if it ever runs out. A generated key is kept for good, so renewing changes nothing for players who pinned it. Let's Encrypt is answered on the secure port itself, so no second port is needed.

**Native clients accept any certificate** (owner), so a host may change theirs freely. A player who wants to be sure pastes the server's certificate or key fingerprint in Connect. Then only that key is accepted, with a plain reason for refusing any other. It is the key that is pinned, not the certificate. Browsers make their own checks, which a page can't change, so a self-signed server shows a warning there.

**Libraries.** TLS uses `rustls` with `ring`: no OpenSSL, and not `aws-lc-rs`, which can need extra build tools on Windows. `webpki-roots` is avoided, as its licence isn't OSI-approved, and so is anything that always brings it in (`rustls-acme`). The system's own certificate store is used instead.

**Two kinds of ping,** both answered by network code, so a frozen window doesn't count:

- The client's, once a second, gives the latency it shows and keeps its clock in step. Single player shows a dash. A busy web page still delays its own timing.
- The server's own, once a second, as nothing a client reports is believed. The numbers in them can't be guessed, so a client can look slower but never faster, and latency must never earn it anything. It is only logged. A connection silent for 30 seconds is dropped, and its character saved.

**Limits** are generous, so that only abuse meets them (numbers are first guesses):

- A client's message may be at most 64 KB. What it sends too fast waits and is never dropped, so a slow moment costs nobody their connection. A client that leaves over 32 MB unread is let go, as is a browser that reads none of an answer for a minute.
- At most 800 connections in all and 100 playing from one public address, which may have more open in all, four times as many, so that many people behind it opening the web client at the same moment all get their pages (owner). For players, an IPv6 customer has a whole network of them, of a size their provider chooses, so its /64 counts as one address, its /56 as 2 and its /48 as 4; none of them has more than one address's connections in all. Addresses on private networks are never counted, as Docker, a router or a tunnel may bring many players in by one. Behind a proxy nobody is counted by address unless the host names the header their proxy sets (`HOW_PROXY_ADDRESS_HEADER`): guessing at it would let anyone choose their address, and counting the proxy would shut players out.
- Someone who isn't playing is let go after 5 minutes on the login screen, 13 with a provider's login under way, or an hour choosing a character, and after 20 tries to log in.

A browser keeps a guest of its own for each server, as native clients do.

## Answering without joining

- **`/_healthz`**, on every port, says whether the game is still ticking (within the last 10 seconds), not only that the web server answers. The program can ask it by itself (`--health`), so the Docker image needs no extra tools.
- **`/_version`** is JSON saying what the server is, its name and its protocol, so a client can tell a Hall of Worlds server from any other. Any web page may ask it.
- **`/_stats`** gives players, characters, memory, CPU and uptime to a dashboard. It needs a key, and without the right one the answer is a plain 404, so the path isn't advertised. Only standalone servers have it.
- **`/web/`** is the web client, and `/` sends browsers there with a temporary redirect, so that it can move again. Browsers with a recent build download only what changed (see [web_delta](../web_delta/web_delta.md)).

## Connect, Continue and Online

**Connect** (owner) checks an address once typing stops, and lets you join only after a server answers. Without a port it tries 24691 and then 443, both at once, preferring the first. The port that answered is saved with the server. A server with another protocol is refused, saying whether to update. In a browser, a certificate the browser won't accept looks the same as no answer.

**Continue and Characters are only for this computer's own server** (owner): single player natively, the page's own server in a browser. Continue plays the latest character there. It needs to have been played on that server and to hold a login for it, which the built-in server never asks for. A page hosted without a game server offers only Connect. Any return to the startup menu forgets the server chosen in Connect.

**Online** (owner) opens the embedded server's secure port, never before the player has connected to it. Turning it on or off while playing asks first, and players are told it went offline on purpose, so they don't keep retrying. While online nobody can pause, guests may join, and the host's developer tools stay the host's alone. Server Options holds the name, public address, listen address and port, player limit, allowed difficulties, router forwarding and the certificate.

**Router forwarding (UPnP)** is off by default (owner). Going online never fails because of it: Server Options says how it went, including when the provider shares one address between homes and no forwarding can help. Forwardings last an hour and are renewed, so a crash leaves one for an hour at most. Behind a proxy it is ignored, with a warning.

## Accounts and logging in

A player has an **account** with up to 8 **characters**. The client greets the server, is told the ways to log in, logs in, is told its characters, chooses or makes one, and is welcomed into its world.

- **Every login chooses a character** (owner), guests and single player included. Only Continue goes straight in.
- **A guest has one character** (owner). They may delete it and make another. A guest is a random secret the client makes for each server, so one server can't use it on another. Losing it loses the character. Nothing of a guest is saved until they make one.
- **Single player needs no login**, and its account may have as many characters as any other.
- **An account plays one character at a time, and the newest connection wins.** A reconnect therefore gets its character back, and items can't be passed between one's own characters.
- **Logins are kept apart from accounts,** so several can lead to one account. Only hashes of them are stored.
- **Names** are 1 to 24 plain letters and digits, with single spaces, apostrophes and hyphens between, and unique on a server whatever their capitals (owner), so nobody can pass for someone else and staff marks can't be faked. Typing folds lookalike letters and accents to plain ones rather than refusing them.
- **Change User** on Character Select forgets that server's login and connects again. Forgetting a server in Connect forgets its login too.

### Providers

Logins go through websites that support OpenID Connect, such as Google, or through Discord (owner). There are no usernames and passwords. The client opens the provider's page in the player's own browser, and the provider sends them back to the server.

**Personal data** (owner): an email address is the only personal information linked to an account, and is used only for logging in. The server asks providers for a verified address and nothing else, and **never stores it**: only a key made from it with the server's login secret. The address goes once to its own player's client, which shows it only at the startup menu and while making a character. An account's id comes from the key, so servers sharing the login secret give a player the same account id. Losing the secret loses those accounts, so a server refuses to start if it is given a different one.

**A login finishes only on the device, and the connection, that began it** (owner). The server gives the browser a one-time receipt, which it takes to the game on the same device: to a port the game listens on at `127.0.0.1` on desktops, through the page's own storage in a browser, or to the app's own address on phones. The client names one of those three ways and never an address. The page allows 10 minutes and the receipt 1 minute. Because a page can read the receipt only from the login address, one opened from anywhere else offers no providers and says which address to open; guests can still play there.

A **session** then saves going through the browser again, until it goes 90 days unused. Real logins are only ever sent over secure connections; guests may use plain ones.

A provider that is set up wrongly or can't be reached at start is left out, with a warning, which may leave guests only.

### Discord

- **Discord is asked only who the player is,** never for an address. Their Discord id is kept on the account, because linking and membership checks need it. Menus show "name on Discord", under the same privacy rule as an address.
- **Link Discord** adds it to an existing account, and either login then opens that account. Accounts are never merged: linking is refused if that Discord user already has one.
- **Discord only** offers no other login and no guests. It stops the server if Discord isn't set up, rather than letting in people it was told not to.
- **Members only** (owner): a bot checks that players are on the host's Discord server at login, when a kept session is used, and every 5 minutes. Guests are refused, and other logins must link Discord first.
- **If Discord can't be reached, players are let in as they are,** so its outage doesn't close the server. If Discord refuses the bot, nobody new is let in, as that is the host's mistake to see at once. Those playing stay in both cases.

## Roles and staff

Every account has **one role** (owner). Built in: Owner, Admin, Developer, Moderator, Player, Moderated, Banned and Guest. A server can add its own.

- **Roles are rows of permissions, not a ladder,** because Developer and Moderator mustn't overlap. Someone needing two hats gets a role made for them.
- **Each debug tool is a permission of its own** (owner, for security). World Time, Freeze Mobs and the dark gates' tools are for Owners and Admins. `HOW_DEBUG_TOOLS` gives everyone connected the rest, so it is only for private test servers.
- **A role lists the roles it may give,** and its holder may act only on accounts holding one of those, never on their own.
- **Banned and Moderated are roles,** so sanctions go through the same rules and the same audit log. They may be given for a time.
- **Staff show a mark by their name,** or can be shown as another role that theirs allows, kept with each character.
- **The Owner** of an embedded server is its own player. A networked server without one makes a code at each start, in its log and data folder. Whoever types `/claim` and the code in chat, logged in to an account, becomes its Owner.
- **Discord roles can map to game roles** (owner), the first match winning, but never to Owner. A role given by hand wins over Discord's and stays, and lets its player in without being on the Discord server, except for Player and Banned. Giving Player by hand is a demotion that Discord can't undo, until staff hand the account back with Follow Discord.

Roles are kept in their own file, outside the saves, so wiping saves leaves them. It may be edited by hand only while the server is stopped. The server refuses to start on a broken one, and keeps the last 10 versions. Every change goes in the audit log by account id, as does every use of a debug tool that does more than look, except by an embedded server's own player.

**Lockdown** (owner): a networked server can't go offline as a player's own does, so staff with the Server Options permission can close it to everyone else. It is remembered over a restart.

## Idling and playtime

Playtime counts only up to 5 minutes after the player last did something (owner), so leaving a game running earns nothing. The most Health and Mana a character can have, and wear on [items](items.md), go by it. A player idle for 15 minutes is disconnected (the host can change this), which is longer than resting to full takes. The embedded server's own player, and roles with that permission, never are.

## Saving

The data folder holds the server's clocks, a folder for each world (its settings, each site entered, its roads), and a file for each character, account and login.

- **RON files,** because people can read and mend them, and new fields with defaults keep old saves loading. One file per site and character, so saving one doesn't rewrite the rest.
- **Characters belong to the server, not to a world,** as they move between worlds. Their file says which world they are in and what they know of each.
- **What has changed is saved every 5 seconds,** and at once when a player leaves, two trade, someone hires or clears a camp, or the game pauses. The server's clocks are saved every 10 seconds, and everything on stopping.
- **A save thread does the writing,** so a slow disk doesn't hold up a tick. It keeps the latest version of each save until it has really been written, retrying after failures, and loads look there first. Stopping waits up to 8 seconds, under the 10 Docker allows.
- **Broken and unreachable are different.** A save that was read and makes no sense is set aside and started again. One that can't be reached is left alone and the player refused, or a locked file would mean a blank character saved over a good one.
- **The game hands over whole save structs** and never knows how they are stored, so another way of storing them can be added.
- **A format number says what a folder holds.** Adding a field with a default doesn't raise it. Raising the oldest accepted format wipes every server's saves, but **moves them to a dated folder rather than deleting them**. Certificates and roles stay.

## Mods

A server reads mods from its data folder at start: herbs, creatures' behaviour and creatures' spells, added or replaced by key. Herbs are sent to players as they join, since both sides use them. The others never leave the server. A file with a mistake is left out, with the reason logged.

## Settings, logs and secrets

- **Variables start `HOW_`,** and those only for development `HOW_DEBUG_` (owner). There is no client or server prefix, because the native client embeds the server. Well-known names keep their usual spelling.
- **Yes-or-no settings** (owner) take `1`, `on`, `true`, `yes` or `0`, `off`, `no`, `false`. Only words that change the default count, and anything else leaves it. Documentation always says `true` or `false`.
- **Every secret can come from a file** named by `<name>_FILE`, which wins if both are set (owner).
- **Settings that disagree stop the server from starting,** saying why, wherever carrying on could let in the wrong people or leave connections unprotected.
- **Logs name accounts and characters by id only** (owner): never names, addresses or tokens. What an account does is logged by its id, what a character does by theirs, and what crosses between the game and the outside, such as chat, by both.
- **Noisy logging goes at a lower level** (`LOG_LEVEL`), not behind a setting. `debug` and `trace` apply only to our own crates, so that Bevy's lines don't bury them.

## Decided, not built

- **Postgres** as an alternative to files, chosen when a server is created, in real relational tables, with a tool to move saves either way. It waits until the saved data has settled. The plan is in [postgres-migration](../postgres-migration.md).
- **Fewer disk writes.** The server's clocks are written every 10 seconds even when nothing happens, and other saves may write more than they need.
- **Following redirects.** Connect should follow a permanent redirect on `/_version` to another port or host.
- **An announce server** listing public games. Server Options already keeps the public address for it. A standalone server would need a setting for its own.
- **Steam logins,** perhaps, as another way to log in.
- **Messages from the game to Discord,** such as achievements, through the same bot, once there is something worth posting.
- **Not settled by the owner:** `/_stats` counting accounts rather than characters; telling a client how many of its moves are waiting, so that it stops walking ahead of a slow server; and spreading the work of entering new wilderness over several frames.

## Where to look

- Code: [server](../server/server.md), [client connection](../client/connection.md), [login](../client/login.md), [character select](../client/character_select.md), [accounts panel](../client/accounts_panel.md), [system menu](../client/system_menu.md)
- Shared: [protocol](../shared/protocol.md), [role](../shared/role.md), [name](../shared/name.md), [difficulty](../shared/difficulty.md), [world](../shared/world.md) (time)
- For hosts and players: [hosting](../../hosting/index.md), [environment variables](../../environment-variables.md), [saves](../../saves.md), [client](../../client.md), [debug menu](../../debug-menu.md)
- Testing a running server: [debug API](../debug-api.md)
