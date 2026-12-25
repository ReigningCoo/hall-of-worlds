//! How a server is run: `ServerOptions`.

use bevy::prelude::*;
use shared::difficulty::Difficulties;

/// How a server is run.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct ServerOptions {
    /// Whether players and guests may use the debug tools too
    /// (`HOW_DEBUG_TOOLS`), not only roles with the permission. The embedded
    /// server's own player is its Owner, and so always may.
    pub dev_tools: bool,
    /// Whether, while no account is the Owner, a claim code is made at start
    /// (a networked server: the embedded server's own player is its Owner).
    pub claims: bool,
    /// Whether the server stops (after saving) once its own player has left,
    /// whoever else is playing: the embedded server's, the game it is in.
    pub exit_without_host: bool,
    /// Whether clients may play without an account (`HOW_GUESTS`).
    pub guests: bool,
    /// Whether a client may stop the world's clock: only the embedded server,
    /// whose one client is the only one playing. Separate from `dev_tools`, so
    /// a test server with those on can't be stopped by anyone connected.
    pub pausable: bool,
    /// Whether an embedded server is open to other players: then its dev
    /// tools are its own player's alone.
    pub online: bool,
    /// The most players at once, 0 for no limit (`HOW_PLAYER_LIMIT`).
    pub player_limit: u16,
    /// Minutes a player may do nothing before being disconnected, 0 for never
    /// (`HOW_IDLE_MINUTES`, `IDLE_MINUTES` by default on a networked server;
    /// an embedded server's host is never sent away).
    pub idle_minutes: u16,
    /// The difficulties characters may have here (`HOW_DIFFICULTIES`, or
    /// Server Options on an embedded server).
    pub difficulties: Difficulties,
    /// Whether `HOW_DIFFICULTIES` set them, so the host can't change them.
    pub difficulties_fixed: bool,
    /// Whether it can be locked down: a networked server (an embedded one goes
    /// offline instead).
    pub lockable: bool,
    /// Whether it is locked down: only accounts with Server Options may play
    /// (`connections::lockdown`). Set at start by `HOW_LOCKDOWN`, or as saved.
    pub lockdown: bool,
    /// Whether every character knows of every poi, for a more relaxed game
    /// (`HOW_ALL_POIS_KNOWN`); otherwise all but towns are hidden until found.
    pub all_pois_known: bool,
    /// The most in a group, hirelings and pending invites counted, as set
    /// (`HOW_GROUP_SIZE`): 0 for `shared::group::DEFAULT_GROUP_SIZE`.
    pub group_size: u8,
}

impl ServerOptions {
    /// The most in a group, hirelings and pending invites counted: at least 2.
    pub fn group_size(&self) -> u8 {
        shared::group::group_size(self.group_size)
    }
}
