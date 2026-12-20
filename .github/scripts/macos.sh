#!/bin/bash
# Checks on the Mac's .dmg (`cargo xtask package`, then `notarize-macos`), run
# by the Build and Nightly workflows on their macOS runner, as the project
# has no Mac of its own to try it on.
#
#   macos.sh check <adhoc|signed|notarized>
#     Mounts target/package/hall-of-worlds.dmg and checks the app and server
#     inside: universal (Apple silicon and Intel), their signatures whole;
#     signed: Developer ID with the hardened runtime and a timestamp;
#     notarized: Gatekeeper accepting them as a player's Mac would
#     (`spctl`, "Notarized Developer ID") and the tickets stapled.
#   macos.sh screenshot <file.png>
#     Starts the game from the .dmg with dev_tools' screenshot variables and
#     a scratch data folder, saving a screenshot; never fails the job (a
#     runner without a usable GPU just gets a notice).
set -euo pipefail

dmg=target/package/hall-of-worlds.dmg
mount=$(mktemp -d)
hdiutil attach "$dmg" -nobrowse -readonly -mountpoint "$mount" >/dev/null
trap 'hdiutil detach "$mount" -quiet || true' EXIT
app="$mount/Hall of Worlds.app"
client="$app/Contents/MacOS/hall-of-worlds"
server="$mount/hall-of-worlds-server"

check() {
    local level=$1
    for program in "$client" "$server"; do
        archs=$(lipo -archs "$program")
        echo "$(basename "$program"): $archs"
        [[ $archs == *arm64* && $archs == *x86_64* ]] || {
            echo "::error::$(basename "$program") isn't universal: $archs"
            exit 1
        }
    done
    test -d "$app/Contents/Resources/assets" || {
        echo "::error::no assets in the app's Contents/Resources"
        exit 1
    }
    codesign --verify --deep --strict --verbose=2 "$app"
    codesign --verify --strict --verbose=2 "$server"
    [[ $level == adhoc ]] && return
    for signed in "$app" "$server"; do
        details=$(codesign --display --verbose=2 "$signed" 2>&1)
        for wanted in "Authority=Developer ID Application" "Timestamp=" "(runtime)"; do
            grep -qF "$wanted" <<<"$details" || {
                echo "::error::$(basename "$signed") has no $wanted"
                exit 1
            }
        done
    done
    echo "Signed with Developer ID, hardened runtime and timestamp"
    [[ $level == signed ]] && return
    gatekeeper --type execute "$app"
    # spctl only judges apps, so the lone server is left to notarytool,
    # which accepted it with the app.
    gatekeeper --type open --context context:primary-signature "$dmg"
    xcrun stapler validate "$app"
    xcrun stapler validate "$dmg"
}

# Gatekeeper's verdict, which must name notarization.
gatekeeper() {
    local verdict
    verdict=$(spctl --assess -vv "$@" 2>&1) || {
        echo "$verdict"
        echo "::error::Gatekeeper refused ${*: -1}"
        exit 1
    }
    echo "$verdict"
    grep -q "source=Notarized Developer ID" <<<"$verdict" || {
        echo "::error::${*: -1} isn't notarized"
        exit 1
    }
}

screenshot() {
    local picture=$1
    mkdir -p "$(dirname "$picture")"
    # At most 5 minutes; the game quits by itself 2 s after the picture.
    HOW_DATA="$(mktemp -d)" HOW_DEBUG_TITLE=Dev: HOW_DEBUG_SCREENSHOT="$picture" \
        perl -e 'alarm shift; exec @ARGV' 300 "$client" || true
    if [[ -f $picture ]]; then
        echo "Screenshot saved: $picture"
    else
        echo "::notice::The game didn't save a screenshot on this runner (no usable GPU?)"
    fi
}

case ${1:-} in
check) check "${2:?adhoc, signed or notarized}" ;;
screenshot) screenshot "${2:?where to save the picture}" ;;
*)
    echo "usage: macos.sh check <adhoc|signed|notarized> | screenshot <file.png>"
    exit 2
    ;;
esac
