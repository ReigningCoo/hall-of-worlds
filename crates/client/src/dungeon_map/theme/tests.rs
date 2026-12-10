use super::*;
use crate::dungeon_map::mesh::Built;
use crate::dungeon_map::outdoor_ground::GroundKind;

/// Every picture a theme can pick, and every tile, is in the assets folder,
/// with a texture's normal map beside it.
#[test]
fn pictures_exist() {
    let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/");
    let exists = |path: String| {
        let path = format!("{assets}{path}");
        assert!(std::path::Path::new(&path).exists(), "missing {path}");
    };
    let kinds = PoiKind::ALL.into_iter().map(Some).chain([None]);
    let levels = [LevelKind::Inn, LevelKind::Hall { origin: 0 }];
    let themes = kinds
        .map(Theme::of)
        .chain(levels.map(|kind| Theme::of_level(Some(kind))));
    for theme in themes {
        for texture in theme.walls.iter().chain(theme.floors) {
            exists(texture.colour_path());
            exists(texture.relief_path());
        }
        for texture in rocks().textures(Cut::Dressed) {
            exists(texture.colour_path());
            exists(texture.relief_path());
        }
        let dressing = theme.pick(Seed::new(1));
        for surface in Surface::ALL {
            match dressing.picture(surface) {
                Picture::Texture(texture) => {
                    exists(texture.colour_path());
                    exists(texture.relief_path());
                }
                Picture::Tile(path) => exists(path.to_owned()),
                Picture::Ground | Picture::Liquid => {}
            }
        }
    }
}

/// Every texture the game ships is one some theme can pick (or the doors',
/// timber's, furniture's, or a town's made surfaces'), so none is left over.
#[test]
fn every_texture_is_used() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/");
    let kinds = PoiKind::ALL.into_iter().map(Some).chain([None]);
    let levels = [LevelKind::Inn, LevelKind::Hall { origin: 0 }];
    let themes: Vec<Theme> = kinds
        .map(Theme::of)
        .chain(levels.map(|kind| Theme::of_level(Some(kind))))
        .collect();
    let mut used: Vec<&str> = themes
        .iter()
        .flat_map(|theme| theme.walls.iter().chain(theme.floors))
        .map(|texture| texture.name)
        .collect();
    used.extend(rocks().textures(Cut::Dressed).map(|texture| texture.name));
    used.extend([DOOR.name, TIMBER.name, FURNITURE.name]);
    used.extend(Built::ALL.map(|built| built_texture(built).name));
    used.extend(GroundKind::ALL.map(|kind| kind.texture().name));
    for file in std::fs::read_dir(folder).unwrap() {
        let name = file.unwrap().file_name().to_string_lossy().into_owned();
        let Some(name) = name.strip_suffix(".jpg") else {
            continue;
        };
        let name = name.strip_suffix("_n").unwrap_or(name);
        assert!(used.contains(&name), "{name} is shipped but never used");
    }
}

/// A site keeps its pick, and different sites don't all pick the same.
#[test]
fn picks_follow_the_seed() {
    let first = STONE.pick(Seed::new(7));
    assert_eq!(first, STONE.pick(Seed::new(7)));
    let floors: std::collections::BTreeSet<&str> = (0..40)
        .map(|seed| STONE.pick(Seed::new(seed)).floor.name)
        .collect();
    assert!(floors.len() > 1, "{floors:?}");
}

/// Walls are drawn natural exactly where the shared rules block them as
/// natural (`PoiKind::natural_walls`), so they block where they are drawn.
#[test]
fn natural_walls_match_the_shared_rule() {
    for kind in PoiKind::ALL {
        let natural = Theme::of(Some(kind)).shape == Shape::Natural;
        assert_eq!(natural, kind.natural_walls(), "{kind:?}");
    }
    assert_eq!(
        Theme::of_level(Some(LevelKind::Wilderness)).shape,
        Shape::Built
    );
}

fn info(kind: LevelKind, index: u32, levels: u32, building: bool, basement: bool) -> LevelInfo {
    LevelInfo {
        kind,
        ruined: false,
        building,
        index,
        levels,
        basement,
        bounds: (0, 0, 9, 9),
        arrival: shared::spot::Spot::middle_of((1, 1)),
        entering_site: false,
        place_name: None,
        ground: Default::default(),
    }
}

fn level(kind: PoiKind, index: u32, levels: u32, building: bool, basement: bool) -> LevelInfo {
    info(LevelKind::Poi(kind), index, levels, building, basement)
}

/// Every level of a cave and a building's basement are in the rock; the
/// building's other floors, ice caves, the Hall and the inn are not.
#[test]
fn underground_levels() {
    let cave = level(PoiKind::RockCave, 2, 3, false, false);
    assert_eq!(underground(&cave), Some(Cut::Natural));
    let basement = level(PoiKind::Castle, 3, 4, true, true);
    assert_eq!(underground(&basement), Some(Cut::Dressed));
    assert_eq!(underground(&level(PoiKind::Castle, 0, 4, true, true)), None);
    assert_eq!(
        underground(&level(PoiKind::Castle, 3, 4, true, false)),
        None
    );
    assert_eq!(
        underground(&level(PoiKind::IceCave, 1, 2, false, false)),
        None
    );
    assert_eq!(underground(&info(LevelKind::Inn, 1, 2, true, false)), None);
}

/// A cave's levels differ, each keeps its pick, and its wall and floor are of
/// the same rock (or the floor is loose).
#[test]
fn rock_levels_vary_and_agree() {
    let seed = Seed::new(11);
    let picks: std::collections::BTreeSet<&str> = (0..12)
        .map(|index| {
            dress_level(
                Some(&level(PoiKind::RockCave, index, 12, false, false)),
                seed,
            )
        })
        .map(|dressing| dressing.wall.name)
        .collect();
    assert!(picks.len() > 4, "{picks:?}");
    let info = level(PoiKind::EarthCave, 1, 3, false, false);
    assert_eq!(
        dress_level(Some(&info), seed),
        dress_level(Some(&info), seed)
    );
    for cut in [Cut::Natural, Cut::Dressed] {
        for n in 0..200 {
            let dressing = rocks().pick(cut, Seed::new(n));
            assert!(rocks().agree(dressing), "{dressing:?}");
        }
    }
}

/// Every rock some wall of each cut looks like can be asked for (mining's
/// way in), and gives a wall of that rock.
#[test]
fn walls_by_rock() {
    use Rock::*;
    for rock in [Granite, Basalt, Limestone, Sandstone, Marble, Slate] {
        let dressing = rocks().of_rock(rock, Cut::Natural, Seed::new(3));
        let dressing = dressing.unwrap_or_else(|| panic!("no natural {rock:?} wall"));
        assert_eq!(rocks().rock_of(dressing.wall), Some(rock));
    }
}
