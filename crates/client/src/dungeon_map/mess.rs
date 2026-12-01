//! Mess on The Way Inn's floor (inn folk plan PR 3): crumbs and spills left
//! by its patrons, sent whole by the server whenever they change
//! (`ServerMessage::InnMess`), drawn as flat decals on the ground until a
//! cleaner clears them. Seen only where the player sees, as plants are.

mod draw;
mod look;
mod news;

pub(super) use draw::draw_mess;
pub(super) use news::{InnMess, take_mess};
