//! Garments' own options as a draft's writer offers them (tailoring plan PR
//! 3b-3): from `shared::clothing::offers` (and underclothes'), each with the
//! values that could come up given those before it, the Shears' asked in
//! `RollRequest::tailored`, the Needle's in `sewn`.

use shared::clothing::{self, ClothingPiece, GarmentAsk, GarmentOpt, Offer};
use shared::item::{ItemKind, Quality};
use shared::item_form::RollRequest;
use shared::rng::Seed;
use shared::underclothes::{self, UnderPiece};

use super::extra_options::{ExtraKey, ExtraOption, ExtraValue, MOST_EXTRA};

/// Both tools' asks as one.
fn joined(request: &RollRequest) -> GarmentAsk {
    (request.tailored.unwrap_or_default()).joined(request.sewn.unwrap_or_default())
}

/// What `kind` offers with `ask`, if it is a garment.
fn offers(kind: ItemKind, ask: &GarmentAsk) -> Option<Vec<Offer>> {
    let rng = &mut Seed::new(0).rng();
    if let Some(piece) = ClothingPiece::of(kind) {
        return Some(clothing::offers(rng, piece, Quality::Legendary, ask));
    }
    let piece = UnderPiece::of(kind)?;
    Some(underclothes::offers(rng, piece, Quality::Legendary, ask))
}

/// "LacedFront" as "Laced front", true and false as Yes and No.
pub fn words(name: &str) -> String {
    match name {
        "true" => return "Yes".to_owned(),
        "false" => return "No".to_owned(),
        _ => {}
    }
    let mut out = String::new();
    for (at, c) in name.chars().enumerate() {
        if at > 0 && c.is_uppercase() {
            out.push(' ');
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// The garment options of `kind`, letting go of asked values no longer
/// offered (an earlier choice changed).
pub fn options(kind: ItemKind, request: &mut RollRequest) -> Vec<ExtraOption> {
    let Some(mut given) = offers(kind, &joined(request)) else {
        return Vec::new();
    };
    // Letting one go may change what comes after it: a few rounds settle it.
    for _ in 0..MOST_EXTRA {
        let stale = joined(request).iter().find(|&(opt, value)| {
            (given.iter().find(|offer| offer.opt == opt))
                .is_none_or(|offer| !offer.values.iter().any(|&(at, _)| at == value))
        });
        let Some((opt, _)) = stale else { break };
        *request = asking(*request, opt, None);
        given = offers(kind, &joined(request)).unwrap_or_default();
    }
    let ask = joined(request);
    (given.into_iter().take(MOST_EXTRA))
        .map(|offer| {
            let tool = if offer.opt.sewn() { "Needle" } else { "Shears" };
            let name = words(&format!("{:?}", offer.opt)).to_lowercase();
            ExtraOption {
                key: ExtraKey::Garment(offer.opt),
                any: format!("Any {name} ({tool})"),
                values: (offer.values.iter())
                    .map(|(at, value)| (ExtraValue::Garment(*at), words(value)))
                    .collect(),
                chosen: ask.get(offer.opt).map(ExtraValue::Garment),
            }
        })
        .collect()
}

/// `request` asking `value` of a garment option, in its tool's ask.
pub fn asking(request: RollRequest, opt: GarmentOpt, value: Option<u8>) -> RollRequest {
    let change = |ask: Option<GarmentAsk>| {
        let ask = ask.unwrap_or_default().without(opt);
        let ask = match value {
            Some(value) => ask.with(opt, value),
            None => ask,
        };
        (!ask.is_empty()).then_some(ask)
    };
    match opt.sewn() {
        true => RollRequest {
            sewn: change(request.sewn),
            ..request
        },
        false => RollRequest {
            tailored: change(request.tailored),
            ..request
        },
    }
}
