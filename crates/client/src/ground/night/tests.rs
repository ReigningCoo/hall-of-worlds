use super::*;

#[test]
fn only_bags_in_the_open_go_by_the_sky() {
    let mut materials = Assets::<StandardMaterial>::default();
    let pair = MemoryPair {
        inside: materials.add(StandardMaterial::default()),
        outside: materials.add(StandardMaterial::default()),
    };
    darken(&pair, 0.1, &mut materials);
    let colour = |of| materials.get(of).unwrap().base_color;
    assert_eq!(colour(&pair.inside), Color::WHITE);
    assert_eq!(colour(&pair.outside), Color::linear_rgb(0.1, 0.1, 0.1));
}

#[test]
fn no_system_asks_for_what_another_of_its_parameters_has() {
    IntoSystem::into_system(remember_outside).initialize(&mut World::new());
    IntoSystem::into_system(darken_outside).initialize(&mut World::new());
}
