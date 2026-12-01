//! Gives the Windows program its name, version and icon, so the taskbar and
//! the file's Details say "Hall of Worlds" rather than the file's name, and
//! Explorer shows the HW icon (drawn by `cargo xtask app-icon`). Nothing for
//! other targets (the web build, Linux, macOS, Android and iOS).
//!
//! Also names two kinds of target for `#[cfg(...)]` in the client's code:
//! `mobile` (Android and iOS) and `desktop` (Windows, macOS and Linux: neither
//! mobile nor the browser).

const ICON: &str = "assets/app_icon/icon.ico";

fn main() {
    println!("cargo:rerun-if-changed={ICON}");
    platform_cfgs();
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource
            .set("FileDescription", "Hall of Worlds")
            .set("ProductName", "Hall of Worlds")
            // Id 1, which the window's icon is loaded by (`app_icon`).
            .set_icon(ICON);
        if let Err(error) = resource.compile() {
            // A missing resource compiler only loses the name and icon, so build
            // anyway.
            println!("cargo:warning=No Windows program name or icon: {error}");
        }
    }
}

/// `cfg(mobile)` and `cfg(desktop)`, from the target being built for (a build
/// script itself runs on the host, so it reads cargo's `CARGO_CFG_*`).
fn platform_cfgs() {
    println!("cargo::rustc-check-cfg=cfg(mobile)");
    println!("cargo::rustc-check-cfg=cfg(desktop)");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    if os == "android" || os == "ios" {
        println!("cargo::rustc-cfg=mobile");
    } else if arch != "wasm32" {
        println!("cargo::rustc-cfg=desktop");
    }
}
