//! The headless arena and trainer (mob combat abilities plan PR 10): scenes
//! of mobs against scripted player bots, run by the server's own rules with
//! no window, scored for how enjoyable the mobs were to meet, brains trained
//! by evolution and replays written. Only the binary `hall-of-worlds-arena`
//! (`cargo xtask arena`) calls it. See `docs/context/server/arena.md`.

mod args;
mod bot;
mod bout;
mod brain;
mod breed;
mod field;
mod fitness;
mod frame;
mod genome;
mod kit;
mod measure;
mod nature;
mod nest;
mod outcome;
mod outputs;
mod replay;
mod scenario;
mod server;
mod sides;
mod tally;
mod train;
mod trial;
mod view;

pub use args::run;
pub(crate) use view::BotView;
