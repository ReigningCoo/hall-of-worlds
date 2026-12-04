//! Why a row can't be run, in words from the language files
//! (`pottery.ftl`): the panel's own reasons and every refusal of the
//! pottery rules (`PotOrderRefused`, `FormRefused`, `FireRefused`).

use shared::lang::{Args, Lang};
use shared::pottery::{FireRefused, FormRefused, PotOrderRefused};

use super::order::Unready;
use crate::common::written;

/// Why a row can't be run, in words.
pub(super) fn unready_words(why: Unready, lang: &Lang) -> String {
    let say = |id: &str| written(lang.render(id, &Args::new()));
    match why {
        Unready::NoSteps => say("pottery-no-steps"),
        Unready::NoForm => say("pottery-no-form"),
        Unready::NoClay => say("pottery-no-clay"),
        Unready::NoGreenware => say("pottery-no-greenware"),
        Unready::OtherInputs => say("pottery-other-inputs"),
        Unready::Refused(PotOrderRefused::NoTool(tool)) => {
            let args = Args::new().text("tool", tool.name());
            written(lang.render("pottery-no-tool", &args))
        }
        Unready::Refused(PotOrderRefused::NotCarried) => say("pottery-not-carried"),
        Unready::Refused(PotOrderRefused::Form(why)) => form_words(why, lang),
        Unready::Refused(PotOrderRefused::Fire(why)) => fire_words(why, lang),
    }
}

fn form_words(why: FormRefused, lang: &Lang) -> String {
    let id = match why {
        FormRefused::NotMade => "pottery-not-made",
        FormRefused::DraftUnfit => "pottery-draft-unfit",
        FormRefused::NotCeramic => "pottery-not-ceramic",
        FormRefused::NoWheel => "pottery-no-wheel",
        FormRefused::Order => "pottery-form-order",
        FormRefused::MissingTool(tool) => {
            let args = Args::new().text("tool", tool.name());
            return written(lang.render("pottery-missing-tool", &args));
        }
        FormRefused::WrongClay => "pottery-wrong-clay",
        FormRefused::TwoTempers => "pottery-two-tempers",
        FormRefused::WrongTemper => "pottery-wrong-temper",
        FormRefused::NeedsGrog => "pottery-needs-grog",
        FormRefused::TooLittleTemper => "pottery-too-little-temper",
        FormRefused::TooLittle => "pottery-too-little-clay",
    };
    written(lang.render(id, &Args::new()))
}

fn fire_words(why: FireRefused, lang: &Lang) -> String {
    let id = match why {
        FireRefused::NotMade => "pottery-not-made",
        FireRefused::DraftUnfit => "pottery-draft-unfit",
        FireRefused::NotGreenware => "pottery-not-greenware",
        FireRefused::OtherKind => "pottery-other-kind",
        FireRefused::NoKiln => "pottery-no-kiln",
        FireRefused::Order => "pottery-fire-order",
        FireRefused::MissingTool(tool) => {
            let args = Args::new().text("tool", tool.name());
            return written(lang.render("pottery-missing-tool", &args));
        }
        FireRefused::NoGlaze => "pottery-no-glaze",
        FireRefused::WrongGlaze => "pottery-wrong-glaze",
        FireRefused::Unsuited => "pottery-unsuited",
        FireRefused::Refractory => "pottery-refractory",
        FireRefused::TooLittleGlaze => "pottery-too-little-glaze",
    };
    written(lang.render(id, &Args::new()))
}
