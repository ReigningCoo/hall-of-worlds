//! The language files built into the program, per language. Shared code can't
//! read files (the web build has none), so they are compiled in.

use super::language::Language;

/// One built-in file: its name (for errors) and what is in it.
pub(super) struct File {
    pub name: &'static str,
    pub text: &'static str,
}

const ENGLISH: &[File] = &[
    File {
        name: "en/common.ftl",
        text: include_str!("en/common.ftl"),
    },
    File {
        name: "en/story.ftl",
        text: include_str!("en/story.ftl"),
    },
    File {
        name: "en/story-plots.ftl",
        text: include_str!("en/story-plots.ftl"),
    },
    File {
        name: "en/talk.ftl",
        text: include_str!("en/talk.ftl"),
    },
    File {
        name: "en/quest-log.ftl",
        text: include_str!("en/quest-log.ftl"),
    },
    File {
        name: "en/item.ftl",
        text: include_str!("en/item.ftl"),
    },
    File {
        name: "en/effect.ftl",
        text: include_str!("en/effect.ftl"),
    },
    File {
        name: "en/map-mark.ftl",
        text: include_str!("en/map-mark.ftl"),
    },
    File {
        name: "en/recipe.ftl",
        text: include_str!("en/recipe.ftl"),
    },
    File {
        name: "en/spell.ftl",
        text: include_str!("en/spell.ftl"),
    },
    File {
        name: "en/spell-tip.ftl",
        text: include_str!("en/spell-tip.ftl"),
    },
    File {
        name: "en/craft.ftl",
        text: include_str!("en/craft.ftl"),
    },
    File {
        name: "en/pottery.ftl",
        text: include_str!("en/pottery.ftl"),
    },
    File {
        name: "en/tutorial.ftl",
        text: include_str!("en/tutorial.ftl"),
    },
    File {
        name: "en/chat.ftl",
        text: include_str!("en/chat.ftl"),
    },
    File {
        name: "en/group.ftl",
        text: include_str!("en/group.ftl"),
    },
    File {
        name: "en/companion.ftl",
        text: include_str!("en/companion.ftl"),
    },
    File {
        name: "en/rune.ftl",
        text: include_str!("en/rune.ftl"),
    },
];

pub(super) fn files(language: Language) -> &'static [File] {
    match language {
        Language::English => ENGLISH,
    }
}
