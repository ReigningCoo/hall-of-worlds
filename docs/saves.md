---
title: Saves and data
nav_order: 3
parent: Client
---

# Saves and data

> **While the game is at this early stage, new versions may wipe saves.**

## Where things are kept

The user's data folder is `%APPDATA%` on Windows, `~/Library/Application Support` on macOS and `~/.local/share` on Linux. On Android it is the app's own folder, which only the app can reach and which goes when it is uninstalled.

| What | Where |
| ---- | ----- |
| A server's saves, and single player's | `Hall of Worlds/server` in the user's data folder, or wherever `HOW_DATA` says |
| In Docker | `/data`, which should be a volume |
| The native client's own files | `Hall of Worlds/client` in the user's data folder |
| A browser's guest token, logins and preferences | The browser's local storage for that server's address |

### In a server's folder

- `server.ron`: the server's own clock, which every world's time goes by.
- `gate-secret.ron`: a random number made the first time the server starts, which decides which World Gate is dark on every planet. Keep it to yourself, as anyone with it could work out what players are meant to find out, and back it up. If it is lost, a new one is made and other gates are dark. If it is damaged, the server won't start until you put back a copy, or delete it to have a new one made.
- `gates.ron`: the dark gates that players have relit, and when, and which of the void creatures guarding them have fallen. If it is lost or damaged, every planet's gates are as if none ever was.
- `worlds/`: each world, its seed, its time, the bandit camps cleared, who was hired from today's hireling boards, the sites in it that have been entered, what players have changed or left in its wilderness, and its roads (`roads/`, each worked out once and kept; safe to delete, as they are worked out again).
  A new world's `world.ron` also holds a random number of its own, which its hidden places are placed by, so the same seed hides them differently on every server. Keep it to yourself, and back it up: if it is lost, a new one is made and every place in that world moves. If the file is damaged, the world can't be opened until you put back a copy. Worlds from before there was one keep their places without it.
- `characters/`: what each character knows, and where they are, with their Trading setting and anything waiting in their receive box from a trade with another player.
- `accounts/` and `logins/`: who owns which characters, and in `accounts/names.ron` every character's name, so none is used twice. No password, token or email address is stored, only keys made from them.
- `roles.ron`: which accounts have which [role](hosting/#roles), and what each role may do. Edit it only while the server is stopped. `roles-backups/` keeps its last 10 versions, and `audit.log` lists every role given, taken or run out.
- `owner-claim.txt`: the code that claims the server, while it has no Owner. It goes once the server is claimed.
- `login-secret.txt`: what email addresses are made into keys with, if players log in through a provider. Losing it loses every account that logs in that way, and anyone with it and your saves can check whether an address has an account here, so back it up and keep it to yourself.
- `login-providers.ron`: the services set up under Logins in Server Options, with their client secrets, so keep it to yourself.
- `stats-key.txt`: the key `/_stats` asks for, unless `HOW_STATS_SECRET` sets one (see [Hosting](hosting/#stats-for-a-dashboard)). Keep it to yourself.
- `tls/`: its certificates (single player's too, once Online has been on). **`tls/key.pem` is its private key**, so keep it to yourself.
- `mods/`: this server's mods, if any (or wherever `HOW_MODS` says): `herbs/` holds herbs added or changed, read at start. See [Environment variables](environment-variables).
- `save_format.ron`: which format the saves here are in.
- `web-history/`: the last few builds of the web client this server served, and what changed between them and the current one, so a browser that has an older build downloads only that. Only on a server serving the web client; safe to delete, at the cost of whole downloads after the next update.
- `old-saves-<date>/`: saves from an older version that can't be used any more. A new version that wipes saves moves `worlds/`, `characters/`, `accounts/` and `logins/` here when it starts, and leaves everything else, such as certificates and roles, in place. This version can't read them, so delete the folder whenever you like.

### In the native client's folder

- `client.ron`: choices kept between runs, such as the interface size, the theme and "Enable Touch" from Settings, the pages the debug menu's Items and Models last showed, the servers joined with Connect (and any certificate pasted in for them), Online with its Server Options, and the window: where it was, its size, and how it was shown (Settings, Graphics). The path can be changed with `HOW_PREFERENCES`. If the game can't read it, it starts with the usual choices and keeps a copy of the file as `client.unreadable.ron`.
- `guest_tokens.ron`: the secret that makes you the same guest on each server, beside `client.ron`. Anyone with it can play as you.
- `logins.ron`: for each server you have logged in to with an account, the token that logs you in again and the account's email address, beside `client.ron`. Anyone with it can play as you there until it runs out. Change User on Character Select removes that server's, and so does forgetting the server in Connect... (or, in a browser, Logout on the startup menu for the page's server).

Clearing a browser's data for a server's address, or losing `guest_tokens.ron`, loses that guest's character, as a guest has no other way to log in.

## Backing up

Copy the server's folder while the server is stopped. Saves are written often while it runs, every few seconds, and everything is saved when it stops. In Docker, back up the volume.

If a site, character or account file makes no sense, the server renames it to end in `.ron.broken` and starts that one again, so nothing is lost for good.

If a file can't be reached at all, because of its permissions or a failing disk, it is left alone, and the player is told to try again soon. If saves can't be written, the server keeps trying while it runs, and logs an error. Stopping waits up to 8 seconds for them.
