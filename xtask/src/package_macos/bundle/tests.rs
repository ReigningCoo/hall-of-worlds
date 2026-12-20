use super::*;

#[test]
fn the_plist_names_the_program_icon_and_versions() {
    let plist = info_plist("0.1.0", "2026.1220.405");
    for line in [
        "<key>CFBundleExecutable</key>\n\t<string>hall-of-worlds</string>",
        "<key>CFBundleIconFile</key>\n\t<string>AppIcon</string>",
        "<key>CFBundleShortVersionString</key>\n\t<string>0.1.0</string>",
        "<key>CFBundleVersion</key>\n\t<string>2026.1220.405</string>",
        "<key>LSMinimumSystemVersion</key>\n\t<string>11.0</string>",
    ] {
        assert!(plist.contains(line), "{line}");
    }
    assert!(plist.ends_with("</dict>\n</plist>\n"));
}
