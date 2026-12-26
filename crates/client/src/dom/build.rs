//! Building checked markup into entities. Only what never changes is set
//! here; each element's `Node` and looks are `restyle`'s, which sees every
//! new `Element`.

use bevy::prelude::*;

use super::attrs::Align;
use super::check::{Checked, CheckedNode};
use super::parts::{
    Canvas, Document, DocumentOf, Element, LabelFor, TemplateBody, TextStyle, Words,
};
use super::pictures::Pictures;
use super::tag::Tag;
use super::theme::Theme;
use crate::widgets::{UiId, item_text};

mod container;
mod details;
mod progress;
mod surfaces;
pub(super) use surfaces::place_of;
pub(super) mod table;
mod title_row;

/// What an element being built is in.
#[derive(Clone, Copy)]
pub(super) struct Inside {
    pub style: TextStyle,
    /// Which copy of a template it is part of: its ids get `.<index>`.
    pub index: Option<usize>,
    /// The root of the document it is in.
    pub document: Entity,
    /// It is in a dialog's `footer`: its row of buttons.
    pub footer: bool,
    /// Which of several documents alike it is in: its ids get `#<id>`.
    pub which: Option<shared::id::Id>,
    /// How far in a `summary` here goes: further in each `details`.
    pub indent: f32,
}

impl Inside {
    /// An id as it is here: in this one of several documents alike, and
    /// numbered in a copy of a template.
    pub fn named(&self, id: UiId) -> UiId {
        let id = self.which.map_or(id, |which| id.in_one(which));
        self.index.map_or(id, |index| id.at(index))
    }
}

/// The font writing in this style is in.
pub(super) fn font_of(style: TextStyle) -> TextFont {
    let mut font = style.size.font();
    if style.bold {
        font = font.with_font_weight(bevy::text::FontWeight::BOLD);
    }
    match style.icons {
        true => TextFont {
            font: crate::fonts::with_icons(),
            ..font
        },
        false => font,
    }
}

/// Whether this writing has an item or kind of item written into it.
pub(super) fn has_items(words: &str) -> bool {
    shared::item_text::has_tokens(words)
}

pub(super) struct Builder<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub theme: &'a Theme,
    pub pictures: &'a Pictures,
    pub assets: &'a AssetServer,
}

impl Builder<'_, '_, '_> {
    /// Builds `nodes` as the last children of `parent`.
    pub fn nodes(&mut self, parent: Entity, nodes: &[CheckedNode], inside: Inside) {
        for node in nodes {
            match node {
                CheckedNode::Element(element) => self.element(parent, element, inside),
                CheckedNode::Text(words) => {
                    self.words(parent, words, inside.style);
                }
            }
        }
    }

    /// Writing in `parent`. Any items or kinds of item written into it
    /// (`${item:<uuid>}`, `${kind:egg}`) are shown as pictures, in among the
    /// words.
    pub fn words(&mut self, parent: Entity, words: &str, style: TextStyle) -> Entity {
        let items = has_items(words);
        let text = (
            // (With items, the words are spans the item text makes.)
            Text::new(if items { "" } else { words }),
            font_of(style),
            TextColor(style.colour),
            TextLayout::justify(style.justify),
        );
        let mut made = self.commands.spawn((text, Words, ChildOf(parent)));
        if items {
            made.insert(item_text(words, style.size));
        }
        made.id()
    }

    fn element(&mut self, parent: Entity, element: &Checked, inside: Inside) {
        if Self::is_surface(element) {
            return self.surface(parent, element, inside);
        }
        let (entity, within) = self.shell(parent, element, inside);
        match element.tag {
            Tag::Template => {
                let body = TemplateBody(element.children.clone());
                self.commands.entity(entity).insert(body);
            }
            Tag::Table => self.table(entity, element, within),
            Tag::Progress => self.progress(entity, element, within.style),
            // A grid or slot of things is its owner's to draw in, as a canvas.
            Tag::Canvas | Tag::ObjectGrid | Tag::ObjectSlot => {
                self.commands.entity(entity).insert(Canvas);
            }
            Tag::Object => {
                let shown = crate::dom::objects::ObjectShown::default();
                self.commands.entity(entity).insert(shown);
            }
            Tag::Panel => self.fixed_panel(entity, element, within),
            Tag::Container => self.container(entity, element, within),
            Tag::Details => self.details(entity, element, within),
            tag if tag.is_control() => self.control(entity, element, within),
            _ => self.nodes(entity, &element.children, within),
        }
    }

    /// An element with nothing in it yet, and what things in it are inside.
    fn shell(&mut self, parent: Entity, element: &Checked, inside: Inside) -> (Entity, Inside) {
        let class = element.attrs.class.as_deref();
        let look = self.theme.look(element.tag, class);
        let style = TextStyle {
            size: look.text.unwrap_or(inside.style.size),
            colour: look.colour.unwrap_or(inside.style.colour),
            justify: match element.attrs.align {
                Some(Align::Left) => Justify::Left,
                Some(Align::Center) => Justify::Center,
                Some(Align::Right) => Justify::Right,
                None => inside.style.justify,
            },
            icons: look.icons || inside.style.icons,
            bold: look.bold || inside.style.bold,
        };
        let part = Element {
            tag: element.tag,
            attrs: element.attrs.clone(),
        };
        let mut entity = self
            .commands
            .spawn((part, Node::default(), style, ChildOf(parent)));
        let numbered = |id: UiId| inside.named(id);
        // A control's or surface's id goes on the widget that shows it.
        let on_widget = element.tag.is_control() || Self::is_surface(element);
        if let Some(id) = element.id.filter(|_| !on_widget) {
            entity.insert(numbered(id));
        }
        if let Some(wanted) = element.label_for {
            entity.insert(LabelFor(numbered(wanted)));
        }
        let footer = inside.footer || element.tag == Tag::Footer;
        let within = Inside {
            style,
            footer,
            ..inside
        };
        (entity.id(), within)
    }
}

/// A document to build: its root, its template, what it is in (if it is
/// inside another's element) and which of several alike it is.
pub(super) type NewDocument = (
    Entity,
    &'static Document,
    Option<&'static ChildOf>,
    Option<&'static DocumentOf>,
);

/// What building a document reads.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct BuildWith<'w, 's> {
    pub commands: Commands<'w, 's>,
    theme: Res<'w, Theme>,
    pictures: Res<'w, Pictures>,
    assets: Res<'w, AssetServer>,
    styles: Query<'w, 's, &'static TextStyle>,
}

/// Builds each new document from its template, but those left for later
/// (`later::BuildLater`, built a few a frame).
pub(super) fn build_documents(
    mut with: BuildWith,
    new: Query<NewDocument, (Added<Document>, Without<super::later::BuildLater>)>,
) {
    for document in &new {
        build_document(&mut with, document);
    }
}

/// Builds one document from its template. One with something wrong in it is
/// left empty, with the error in the log.
pub(super) fn build_document(
    with: &mut BuildWith,
    (root, Document(template), parent, which): (
        Entity,
        &Document,
        Option<&ChildOf>,
        Option<&DocumentOf>,
    ),
) {
    let nodes = match template.checked() {
        Ok(nodes) => nodes,
        Err(error) => {
            error!("markup `{}`:{error}", template.name);
            return;
        }
    };
    // Inside another document's element, it writes as that does.
    let around = parent.and_then(|parent| with.styles.get(parent.parent()).ok());
    let style = around.copied().unwrap_or(TextStyle {
        size: with.theme.text,
        colour: with.theme.colour,
        justify: Justify::Left,
        icons: false,
        bold: false,
    });
    with.commands.entity(root).insert(style);
    let mut builder = Builder {
        commands: &mut with.commands,
        theme: &with.theme,
        pictures: &with.pictures,
        assets: &with.assets,
    };
    let inside = Inside {
        style,
        index: None,
        document: root,
        footer: false,
        which: which.map(|DocumentOf(which)| *which),
        indent: 0.0,
    };
    builder.nodes(root, &nodes, inside);
}

#[cfg(test)]
mod frame_tests;
#[cfg(test)]
pub(super) mod tests;
