//! What `cargo xtask` prints for help: every task and what it does.

pub(crate) const USAGE: &str = "\
Usage: cargo xtask <task>

Tasks:
  test [--all]
          Check formatting, type-check and lint (warnings are errors) for
          both native and the browser (wasm), then run the tests. Run this
          before merging. A crate's tests are skipped if its test binary and
          the files they read are unchanged since they passed (relinking
          alone doesn't count); --all (or the CI variable being set) runs
          every one.
  lint    The same checks without the tests, and the file size, WebGL 2,
          Dockerfile and icon checks, and that nothing left out of the
          tests has one. The pre-commit hook runs this.
          Both also lint the client for Android when ANDROID_NDK_HOME is
          set (with cargo-ndk), and otherwise say it was skipped.
  sizes   Lower the entries in xtask/large-files.txt to the files' sizes
          now, removing files back under the limit.
  icons   Draw the game-icons.net icons listed in xtask/icons.txt into
          the client's assets as PNGs, removing those no longer listed.
  textures
          Make the Poly Haven textures listed in xtask/textures.ron into the
          client's assets (downloaded once into polyhaven/ in cargo's target
          folder), removing those no longer listed, and credit their authors.
  app-icon
          Make the game's own icon (a gate with a planet inside, from
          tools/art/icon/) into the client's assets: PNGs, the favicons,
          the Windows .ico and the Mac's .icns.
  hooks   Turn on the pre-commit hook for this checkout (once per clone).
  package Release build of the native client and server, put together
          with the game assets in package/ in cargo's target folder
          (target/package/ unless cargo is set to build elsewhere: what
          the Build workflow uploads). On macOS, hall-of-worlds.dmg
          instead: a universal Hall of Worlds.app (assets inside) and the
          server, signed with Developer ID (MACOS_CERTIFICATE_P12_BASE64,
          MACOS_CERTIFICATE_PASSWORD, IOS_TEAM_ID) when set, ad hoc
          without them.
  notarize-macos
          Have Apple notarize the app, server and .dmg package made on
          macOS, with the APP_STORE_CONNECT_* key, and staple the tickets
          on. Needs the signing secrets too, macOS and Xcode: run in CI.
  package-android
          The Android app (an APK, 64-bit ARM) in android/ in cargo's
          target folder: cargo-ndk, then Gradle in mobile/android/. Signed
          with the release key from ANDROID_KEYSTORE_BASE64,
          ANDROID_KEYSTORE_PASSWORD, ANDROID_KEY_ALIAS and
          ANDROID_KEY_PASSWORD, or the debug key without them. Needs the
          Android NDK and SDK, Java 17 and Gradle: built in CI.
  package-ios [--simulator]
          The iOS app in ios/ in cargo's target folder: the simulator's
          app zipped (for this kind of Mac, Intel or Apple silicon) and an
          .ipa (64-bit ARM), from static libraries, XcodeGen and
          xcodebuild in mobile/ios/. --simulator makes only the
          simulator's, without the secrets. The .ipa is signed for
          App Store Connect with IOS_CERTIFICATE_P12_BASE64,
          IOS_CERTIFICATE_PASSWORD, IOS_PROFILE_BASE64 and IOS_TEAM_ID,
          or unsigned without them. Needs macOS, Xcode and XcodeGen:
          built in CI.
  upload-ios
          Send the signed .ipa package-ios made to App Store Connect
          (TestFlight) with xcrun altool and the API key from
          APP_STORE_CONNECT_KEY_ID, APP_STORE_CONNECT_ISSUER_ID and
          APP_STORE_CONNECT_KEY_BASE64. Needs macOS and Xcode: run in CI.
  latest  Debug build with the debug API, copied with the assets into
          latest/ in cargo's target folder as hall-of-worlds-latest, with
          play.cmd to start it (debug API on port 15712): a copy to play
          that never blocks a build.
  compress-web <dir>
          Write a brotli copy (<file>.br) beside each file of a web build
          (`trunk build`'s dist folder) that compresses well, for the
          server to send browsers instead.
  web-deltas <dir> <old wasm>...
          Write a delta (deltas/<hash>.dcz) into a web build for each old
          build's wasm given, for the server to send browsers that have
          that old build. Give the wasm as published, never rebuilt.
  fight [fights=2000] [armour=none|padded|leather|mail|plate] [skill=0]
          Fights between equal median creatures by the combat rules, with
          each kind of weapon: how many seconds they last.
  arena list | play <scene or category> | train <category> [key=value...]
          The headless arena: mobs' brains in scenes against player bots,
          by the server's own rules. play writes replays of the
          hand-written scores (or net=<file>); train evolves a brain
          (generations=20 population=16 bouts=1 seed=1 threads=), writing
          it, a log and the best's replays to arena/ in the target folder.
";
