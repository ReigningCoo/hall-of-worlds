//! The tracked quest's box as markup: dark like the map's hover box, in the
//! window's top right corner under the minimap (`show` keeps its place). Its
//! heading and "Return to" line are copies of a template per marker colour,
//! as writing takes its class's colour only when made. Nothing goes round the
//! box, each piece naming its own `form` instead: being placed, it would take
//! no room in a form, and the pointer's search never looks inside something
//! the pointer is off (`dom`'s `Hit`), so no click or tap would reach it.

use bevy::prelude::*;

use crate::dom::{Click, Template, document, top_strip};
use crate::quests::{InnBook, OpenQuestLog, QuestBook, followed_quest};
use crate::widgets::UiId;

pub(super) static TRACKED: Template = crate::html!(
    "tracked",
    r#"
<div id="box" form="tracked" top="0" right="8" hidden>
  <span class="tip">
    <div id="lines" form="tracked" class="tight"/>
  </span>
</div>
<template id="head_yellow" form="tracked"><span id="head" form="tracked" class="joined"><span id="mark" form="tracked" class="mark-yellow"/><p id="name" form="tracked"/></span></template>
<template id="head_blue" form="tracked"><span id="head" form="tracked" class="joined"><span id="mark" form="tracked" class="mark-blue"/><p id="name" form="tracked"/></span></template>
<template id="head_orange" form="tracked"><span id="head" form="tracked" class="joined"><span id="mark" form="tracked" class="mark-orange"/><p id="name" form="tracked"/></span></template>
<template id="head_grey" form="tracked"><span id="head" form="tracked" class="joined"><span id="mark" form="tracked" class="mark-grey"/><p id="name" form="tracked"/></span></template>
<template id="line" form="tracked"><p id="line" form="tracked"/></template>
<template id="return_yellow" form="tracked"><span id="return" form="tracked" class="joined"><p id="to" form="tracked"/><span id="ready" form="tracked" class="mark-yellow"/></span></template>
<template id="return_blue" form="tracked"><span id="return" form="tracked" class="joined"><p id="to" form="tracked"/><span id="ready" form="tracked" class="mark-blue"/></span></template>
<template id="return_orange" form="tracked"><span id="return" form="tracked" class="joined"><p id="to" form="tracked"/><span id="ready" form="tracked" class="mark-orange"/></span></template>
"#
);

/// The box's document, over the game's view like the minimap.
pub(super) fn spawn_box(mut commands: Commands) {
    let over = (document(&TRACKED), GlobalZIndex(10));
    commands.spawn(over).insert(top_strip());
}

/// A click or tap anywhere on the box, once built, opens the Quest Log on
/// the quest followed.
pub(super) fn bind_box(new: Query<(Entity, &UiId), Added<UiId>>, mut commands: Commands) {
    for (entity, id) in &new {
        if id.parts() == ("tracked", "box") {
            commands.entity(entity).observe(open_log);
        }
    }
}

fn open_log(
    mut click: On<Click>,
    (book, inn): (Res<QuestBook>, Res<InnBook>),
    mut open: MessageWriter<OpenQuestLog>,
) {
    click.propagate(false);
    if let Some(quest) = followed_quest(&book, &inn) {
        open.write(OpenQuestLog(quest));
    }
}
