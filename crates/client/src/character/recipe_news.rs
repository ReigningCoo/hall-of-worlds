//! What the server says of the recipe book (`RecipeNews`): a recipe written
//! or marked goes into the sheet's book as the server's has it, and a refusal
//! is told as a notice (the panels check the same rules first, so one is
//! rarely seen).

use bevy::prelude::*;
use shared::protocol::{RecipeNews, RecipeRefused, ServerMessage};
use shared::recipe::RecipeBook;

use crate::connection::FromServer;
use crate::notices::Notify;

/// Changes the book as the server's was. A scroll read comes with `Sheet`.
pub(super) fn take_in(book: &mut RecipeBook, news: &RecipeNews) {
    match news {
        RecipeNews::Written(own) => book.remember(own.clone()),
        RecipeNews::Marked(entry) => {
            // Never refused here: the server's book took it.
            let _ = book.set_favourite(entry, entry.favourite());
        }
        RecipeNews::Inserted(_) | RecipeNews::Refused(_) => {}
    }
}

pub(super) fn tell_refused(
    mut from_server: MessageReader<FromServer>,
    mut notify: MessageWriter<Notify>,
) {
    for FromServer(message) in from_server.read() {
        if let ServerMessage::Recipe(RecipeNews::Refused(why)) = message {
            notify.write(Notify(refusal_words(*why).to_owned()));
        }
    }
}

fn refusal_words(why: RecipeRefused) -> &'static str {
    match why {
        RecipeRefused::Scroll => "That scroll can't be read.",
        RecipeRefused::Known => "Already in your recipe book.",
        RecipeRefused::NotInBook => "That isn't in your recipe book.",
        RecipeRefused::FavouritesFull => "You have as many favourites there as there may be.",
        RecipeRefused::Name => "That name can't be used.",
        RecipeRefused::Formula => "That formula can't be written down.",
        RecipeRefused::Draft => "That design can't be written down.",
    }
}

#[cfg(test)]
mod tests;
