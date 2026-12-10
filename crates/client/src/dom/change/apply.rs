//! Making the changes asked for through `Dom`, one at a time and in order.
//! It has the whole world to itself (an exclusive system: nothing else runs
//! meanwhile), so each change sees what the one before it made.

use std::borrow::Cow;

use bevy::prelude::*;

use super::options::{set_option_pictures, set_options, set_options_greyed};
use super::rows::{are_rows, copy_rows};
use super::{Change, DomChange};
use crate::dom::build::{Builder, Inside, has_items};
use crate::dom::details::Indent;
use crate::dom::later::BuildLater;
use crate::dom::parts::{
    Bar, Control, ControlOf, DocumentOf, Element, SurfaceOf, TemplateBody, TextStyle, Words,
};
use crate::dom::pictures::Pictures;
use crate::dom::theme::Theme;
use crate::widgets::{ItemText, RaisePanel, UiId, item_text};

pub(in crate::dom) fn apply_changes(world: &mut World) {
    let asked: Vec<DomChange> = world
        .resource_mut::<Messages<DomChange>>()
        .drain()
        .collect();
    let kept = std::mem::take(&mut world.resource_mut::<WaitingChanges>().0);
    let waiting = world
        .query_filtered::<(), With<BuildLater>>()
        .iter(world)
        .next()
        .is_some();
    // Those kept go first, in order.
    let mut still = Vec::new();
    for DomChange { id, change } in kept.into_iter().chain(asked) {
        // A change to an element of a document still waiting to be built
        // waits too, and so does any after it to the same one.
        let behind = still.iter().any(|kept: &DomChange| kept.id == id);
        let found = match behind {
            true => None,
            false => find(world, &id),
        };
        if behind || (waiting && found.is_none()) {
            still.push(DomChange { id, change });
            continue;
        }
        let Some(entity) = found else {
            warn!("no element is `{id}`");
            continue;
        };
        let done = match change {
            Change::Text(words) => set_text(world, entity, words),
            Change::Set(name, value) => edit(world, entity, |element| {
                let value = value.map(Cow::Owned);
                element.attrs.set(element.tag, &name, value)
            }),
            Change::Clear(name) => edit(world, entity, |element| {
                element.attrs.clear(element.tag, &name)
            }),
            Change::Copy { template, index } => copy(world, entity, &template, index),
            Change::Options(options) => set_options(world, entity, options),
            Change::OptionPictures(pictures) => set_option_pictures(world, entity, pictures),
            Change::OptionsGreyed(greyed) => set_options_greyed(world, entity, greyed),
            Change::Raise => raise(world, entity),
            Change::Empty => {
                world.entity_mut(entity).despawn_related::<Children>();
                Ok(())
            }
        };
        if let Err(problem) = done {
            warn!("`{id}`: {problem}");
        }
        world.flush();
    }
    world.resource_mut::<WaitingChanges>().0 = still;
}

/// Changes to documents still waiting to be built (`later`), kept in order.
#[derive(Resource, Default)]
pub(in crate::dom) struct WaitingChanges(Vec<DomChange>);

/// The element with this id, as written.
fn find(world: &mut World, id: &str) -> Option<Entity> {
    type Named = Or<(With<Element>, With<ControlOf>)>;
    let mut ids = world.query_filtered::<(Entity, &UiId, Option<&ControlOf>), Named>();
    let found = ids
        .iter(world)
        .find(|(_, known, _)| known.to_string() == id);
    // A control's id is on its widget: the element is what holds that.
    found.map(|(entity, _, control)| control.map_or(entity, |control| control.0))
}

/// Changes an element's attributes, if the change is allowed.
fn edit(
    world: &mut World,
    entity: Entity,
    change: impl FnOnce(&mut Element) -> Result<(), String>,
) -> Result<(), String> {
    let element = world.get::<Element>(entity).ok_or("it has gone")?;
    // On a copy, so a refused change leaves the element as it was.
    let mut changed = element.clone();
    change(&mut changed)?;
    if let Some(mut element) = world.get_mut::<Element>(entity) {
        *element = changed;
    }
    Ok(())
}

/// Brings the panel round this element to the front.
fn raise(world: &mut World, entity: Entity) -> Result<(), String> {
    let Control(widget) = world.get::<Control>(entity).ok_or("it is not a panel")?;
    world.write_message(RaisePanel(*widget));
    Ok(())
}

/// The words straight inside an element, or on its bar.
fn words_of(world: &World, entity: Entity) -> Vec<Entity> {
    let holder = world.get::<Bar>(entity).map_or(entity, |bar| bar.0);
    let children = world.get::<Children>(holder);
    let children = children
        .map(|children| children.to_vec())
        .unwrap_or_default();
    let is_words = |child: &Entity| world.get::<Words>(*child).is_some();
    children.into_iter().filter(is_words).collect()
}

fn set_text(world: &mut World, entity: Entity, mut words: String) -> Result<(), String> {
    // A button's words are its widget's.
    if let Some(Control(widget)) = world.get::<Control>(entity).copied() {
        let held = world.get::<Children>(widget).map(|held| held.to_vec());
        let mut held = held.unwrap_or_default().into_iter();
        let label = held.find(|child| world.get::<Text>(*child).is_some());
        let label = label.ok_or("it has no words to change")?;
        if let Some(mut text) = world.get_mut::<Text>(label) {
            text.0 = words;
        }
        return Ok(());
    }
    let mut old = words_of(world, entity).into_iter();
    match old.next() {
        Some(first) => {
            // With items written in, they show as the items; without, any
            // shown before go.
            let size = world.get::<TextStyle>(entity).map(|style| style.size);
            let mut shown = world.entity_mut(first);
            shown.despawn_related::<Children>();
            match size.filter(|_| has_items(&words)) {
                Some(size) => {
                    shown.insert(item_text(words, size));
                    words = String::new();
                }
                None => {
                    shown.remove::<ItemText>();
                }
            }
            if let Some(mut text) = world.get_mut::<Text>(first) {
                text.0 = words;
            }
            old.for_each(|extra| world.entity_mut(extra).despawn());
        }
        None => {
            let style = *world.get::<TextStyle>(entity).ok_or("it has no writing")?;
            build(world, |builder| {
                builder.words(entity, &words, style);
            });
        }
    }
    Ok(())
}

fn copy(world: &mut World, into: Entity, template: &str, index: usize) -> Result<(), String> {
    let template = find(world, template).ok_or_else(|| format!("no template is `{template}`"))?;
    let body = world.get::<TemplateBody>(template);
    let nodes = body.ok_or("that is not a template")?.0.clone();
    let style = *world.get::<TextStyle>(into).ok_or("it has no writing")?;
    let inside = Inside {
        style,
        index: Some(index),
        document: document_of(world, into),
        footer: false,
        which: which_of(world, document_of(world, into)),
        indent: indent_of(world, into),
    };
    if are_rows(&nodes) {
        return copy_rows(world, into, &nodes, inside);
    }
    build(world, |builder| builder.nodes(into, &nodes, inside));
    Ok(())
}

/// The root of the document `entity` is in: the nearest thing holding it
/// that is one, or that is a surface of one.
fn document_of(world: &World, entity: Entity) -> Entity {
    let mut at = entity;
    loop {
        if let Some(SurfaceOf(document)) = world.get::<SurfaceOf>(at) {
            return *document;
        }
        match world.get::<ChildOf>(at) {
            Some(parent) => at = parent.parent(),
            None => return at,
        }
    }
}

/// How far in a summary at `entity` goes: as its nearest `details`' rows.
fn indent_of(world: &World, entity: Entity) -> f32 {
    let mut at = Some(entity);
    while let Some(here) = at {
        if let Some(Indent(indent)) = world.get::<Indent>(here) {
            return *indent;
        }
        at = world.get::<ChildOf>(here).map(ChildOf::parent);
    }
    0.0
}

/// Which of several documents alike this root is, if it is one.
fn which_of(world: &World, document: Entity) -> Option<shared::id::Id> {
    world
        .get::<DocumentOf>(document)
        .map(|DocumentOf(which)| *which)
}

/// Runs `with` on a builder, with the theme as it is now.
pub(super) fn build(world: &mut World, with: impl FnOnce(&mut Builder)) {
    let assets = world.resource::<AssetServer>().clone();
    world.resource_scope(|world, theme: Mut<Theme>| {
        world.resource_scope(|world, pictures: Mut<Pictures>| {
            let mut commands = world.commands();
            with(&mut Builder {
                commands: &mut commands,
                theme: &theme,
                pictures: &pictures,
                assets: &assets,
            });
        });
    });
}
