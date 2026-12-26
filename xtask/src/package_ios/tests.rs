use super::*;

fn only_simulator(args: &[&str]) -> Result<bool, String> {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    simulator_only(&args)
}

#[test]
fn apple_silicon_builds_as_the_project_says() {
    let simulator = Simulator::for_mac("aarch64");
    assert_eq!(simulator.triple, "aarch64-apple-ios-sim");
    assert_eq!(simulator.archs, None);
}

#[test]
fn intel_builds_for_intel() {
    let simulator = Simulator::for_mac("x86_64");
    assert_eq!(simulator.triple, "x86_64-apple-ios");
    assert_eq!(simulator.archs, Some("ARCHS=x86_64"));
}

#[test]
fn both_are_built_unless_asked() {
    assert_eq!(only_simulator(&[]), Ok(false));
    assert_eq!(only_simulator(&["--simulator"]), Ok(true));
}

#[test]
fn other_arguments_are_refused() {
    assert!(only_simulator(&["--simulater"]).is_err());
    assert!(only_simulator(&["--simulator", "--phone"]).is_err());
}
