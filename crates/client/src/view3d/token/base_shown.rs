//! A token's base shown or hidden as its `Token::no_base` changes after it
//! was made: a creature that has just died (`common::Fallen`) loses its base.

use bevy::prelude::*;

use super::TokenView;
use crate::common::Token;

/// Hides (or shows again) the base of every token whose `no_base` changed.
pub fn show_bases(
    tokens: Query<&Token, Changed<Token>>,
    views: Query<&TokenView>,
    mut shown: Query<&mut Visibility>,
) {
    for view in &views {
        let Ok(token) = tokens.get(view.owner) else {
            continue;
        };
        let wanted = match token.no_base {
            true => Visibility::Hidden,
            false => Visibility::Inherited,
        };
        for part in [view.body, view.outline] {
            if let Ok(mut visibility) = shown.get_mut(part) {
                visibility.set_if_neq(wanted);
            }
        }
        if token.no_base
            && let Ok(mut visibility) = shown.get_mut(view.xray_body)
        {
            visibility.set_if_neq(Visibility::Hidden);
        }
        if token.no_base
            && let Ok(mut visibility) = shown.get_mut(view.xray_outline)
        {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}
