//! Which Macs the simulator's app is for: a simulator runs programs for the
//! Mac's own processor, so the app is built for the kind it is built on.

/// How to build the simulator's app.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Simulator {
    /// Rust's target for the client library.
    pub(super) triple: &'static str,
    /// A build setting for `xcodebuild`, where `project.yml`'s `ARCHS`
    /// (`arm64`) isn't right.
    pub(super) archs: Option<&'static str>,
}

impl Simulator {
    /// The one for a Mac with this processor, named as in
    /// `std::env::consts::ARCH`.
    pub(super) fn for_mac(arch: &str) -> Self {
        if arch == "x86_64" {
            Self {
                triple: "x86_64-apple-ios",
                archs: Some("ARCHS=x86_64"),
            }
        } else {
            Self {
                triple: "aarch64-apple-ios-sim",
                archs: None,
            }
        }
    }
}
