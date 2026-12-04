use bevy::prelude::*;
use shared::crafting_bench::Craft;

use super::{room, tool_shell};

/// Every tool a bench takes stands on its foot within the room it has, and is
/// simple enough for the map.
#[test]
fn every_tool_is_small_and_stands_on_its_foot() {
    let (mut meshes, mut materials) = (Assets::<Mesh>::default(), Assets::default());
    for kind in [Craft::Alchemy.tools(), Craft::Forge.tools()].concat() {
        let (reach, tallest) = room(kind);
        let shell = tool_shell(kind, &mut meshes, &mut materials).expect("a model");
        let low = (shell.positions.iter()).fold(f32::MAX, |low, p| low.min(p.y));
        let high = (shell.positions.iter()).fold(f32::MIN, |high, p| high.max(p.y));
        let across =
            (shell.positions.iter()).fold(0.0f32, |most, p| most.max(p.x.abs().max(p.z.abs())));
        assert!(low.abs() < 0.3, "{kind:?} stands at {low}");
        assert!(
            high <= tallest + 0.3 && high > tallest * 0.3,
            "{kind:?} is {high} tall"
        );
        assert!(across <= reach + 0.3, "{kind:?} reaches {across}");
        assert!(shell.len() < 3000, "{kind:?}: {} triangles", shell.len());
    }
}

/// Tailoring's tools on a Spinning Wheel or Tailor's Table (the small ones
/// lying flat) stand on their feet within their room.
#[test]
fn tailoring_tools_fit_their_benches() {
    let (mut meshes, mut materials) = (Assets::<Mesh>::default(), Assets::default());
    for kind in [Craft::SpinningWheel.tools(), Craft::TailorTable.tools()].concat() {
        let (reach, tallest) = room(kind);
        let shell = tool_shell(kind, &mut meshes, &mut materials).expect("a model");
        let low = (shell.positions.iter()).fold(f32::MAX, |low, p| low.min(p.y));
        let high = (shell.positions.iter()).fold(f32::MIN, |high, p| high.max(p.y));
        let across =
            (shell.positions.iter()).fold(0.0f32, |most, p| most.max(p.x.abs().max(p.z.abs())));
        assert!(low.abs() < 0.3, "{kind:?} stands at {low}");
        assert!(
            high <= tallest + 0.3 && high > 0.0,
            "{kind:?} is {high} tall"
        );
        assert!(across <= reach + 0.3, "{kind:?} reaches {across}");
        assert!(shell.len() < 3000, "{kind:?}: {} triangles", shell.len());
    }
}

/// Glassblowing's and Pottery's tools (the Glass Pot standing, the rest
/// lying flat) stand on their feet within their room.
#[test]
fn glass_and_pottery_tools_fit_their_benches() {
    let (mut meshes, mut materials) = (Assets::<Mesh>::default(), Assets::default());
    for kind in [Craft::GlassFurnace.tools(), Craft::PottersWheel.tools()].concat() {
        let (reach, tallest) = room(kind);
        let shell = tool_shell(kind, &mut meshes, &mut materials).expect("a model");
        let low = (shell.positions.iter()).fold(f32::MAX, |low, p| low.min(p.y));
        let high = (shell.positions.iter()).fold(f32::MIN, |high, p| high.max(p.y));
        let across =
            (shell.positions.iter()).fold(0.0f32, |most, p| most.max(p.x.abs().max(p.z.abs())));
        assert!(low.abs() < 0.3, "{kind:?} stands at {low}");
        assert!(
            high <= tallest + 0.3 && high > 0.0,
            "{kind:?} is {high} tall"
        );
        assert!(across <= reach + 0.3, "{kind:?} reaches {across}");
        assert!(shell.len() < 3000, "{kind:?}: {} triangles", shell.len());
    }
}

/// The Jeweller's Bench's tools (its own lying flat) stand on their feet
/// within their room.
#[test]
fn jewellery_tools_fit_their_bench() {
    let (mut meshes, mut materials) = (Assets::<Mesh>::default(), Assets::default());
    for kind in Craft::JewellersBench.tools() {
        let (reach, tallest) = room(kind);
        let shell = tool_shell(kind, &mut meshes, &mut materials).expect("a model");
        let low = (shell.positions.iter()).fold(f32::MAX, |low, p| low.min(p.y));
        let high = (shell.positions.iter()).fold(f32::MIN, |high, p| high.max(p.y));
        let across =
            (shell.positions.iter()).fold(0.0f32, |most, p| most.max(p.x.abs().max(p.z.abs())));
        assert!(low.abs() < 0.3, "{kind:?} stands at {low}");
        assert!(
            high <= tallest + 0.3 && high > 0.0,
            "{kind:?} is {high} tall"
        );
        assert!(across <= reach + 0.3, "{kind:?} reaches {across}");
        assert!(shell.len() < 3000, "{kind:?}: {} triangles", shell.len());
    }
}
