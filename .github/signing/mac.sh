#!/bin/bash
# Signs the Mac's app and server, has Apple notarize them, and makes the .dmg:
#   mac.sh <unsigned.tar.gz> <signed.dmg>
# Reads MACOS_CERTIFICATE_P12_BASE64, MACOS_CERTIFICATE_PASSWORD, APPLE_TEAM_ID
# and the three APP_STORE_CONNECT_... variables, and the night's VERSION.
# MAC_TRIAL=true leaves Apple out, to try the rest: it signs with a made-up
# certificate if one is given, or else with none.
set -euo pipefail
archive=$1 result=$2
trial=${MAC_TRIAL:-false}
fail() { echo "::error::$1"; exit 1; }
. "$(dirname "$0")/silence.sh"

umask 077
keys=$(mktemp -d)
work=$(mktemp -d)
keychain=$keys/signing.keychain-db
tidy() {
    security delete-keychain "$keychain" 2>/dev/null || true
    rm -rf "$keys" "$work"
}
trap tidy EXIT
contents="$work/Hall of Worlds"
app="$contents/Hall of Worlds.app"
server="$contents/hall-of-worlds-server"
dmg="$work/hall-of-worlds.dmg"

# 1. Unpacked: the app and the server, with no links, this game's and at this
#    version.
[[ "${VERSION:-}" =~ ^v([0-9]+)\.([0-9]+)\.([0-9]+)(-test[0-9]*)?$ ]] || fail "The version isn't like v0.2.0"
version=${BASH_REMATCH[1]}.${BASH_REMATCH[2]}.${BASH_REMATCH[3]}
umask 022
mkdir "$contents"
tar -xzf "$archive" -C "$contents"
[ "$(ls -A "$contents")" = $'Hall of Worlds.app\nhall-of-worlds-server' ] || fail "Something else is in the archive"
[ -z "$(find "$contents" ! -type f ! -type d)" ] || fail "A link is in the archive"
said() { plutil -extract "$1" raw "$app/Contents/Info.plist"; }
[ "$(said CFBundleIdentifier)" = com.hallofworlds.game ] || fail "The app isn't this game"
[ "$(said CFBundleExecutable)" = hall-of-worlds ] || fail "The app starts another program"
[ "$(said CFBundleShortVersionString)" = "$version" ] || fail "The app's own version isn't $version"
for program in "$app/Contents/MacOS/hall-of-worlds" "$server"; do
    [ "$(lipo -archs "$program" | tr ' ' '\n' | sort | xargs)" = "arm64 x86_64" ] || fail "A program isn't for both kinds of Mac"
done
umask 077

# 2. The certificate, in a keychain of its own.
decode() { tr -d ' \t\r\n' <<<"${!1}" | base64 --decode >"$2" 2>/dev/null || fail "$1 isn't base64"; }
certificate() {
    local pass line identity
    local -a others=()
    pass=$(openssl rand -hex 24)
    security create-keychain -p "$pass" "$keychain"
    security set-keychain-settings -lut 21600 "$keychain"
    security unlock-keychain -p "$pass" "$keychain"
    decode MACOS_CERTIFICATE_P12_BASE64 "$keys/certificate.p12"
    security import "$keys/certificate.p12" -P "$MACOS_CERTIFICATE_PASSWORD" -A -t cert -f pkcs12 \
        -k "$keychain" >/dev/null || fail "MACOS_CERTIFICATE_PASSWORD doesn't open the certificate"
    rm "$keys/certificate.p12"
    security set-key-partition-list -S apple-tool:,apple: -s -k "$pass" "$keychain" >/dev/null
    # First in the list codesign searches, keeping the others
    while IFS= read -r line; do
        others+=("$(sed 's/^ *"//; s/"$//' <<<"$line")")
    done < <(security list-keychains -d user)
    security list-keychains -d user -s "$keychain" ${others[@]+"${others[@]}"}
    # Its name is the holder's, so only its number is kept
    # A made-up one is never valid (-v)
    identity=$(security find-identity ${valid[@]+"${valid[@]}"} -p codesigning "$keychain" |
        awk -v team="($APPLE_TEAM_ID)\"" 'index($0, "\"Developer ID Application: ") && index($0, team) { print $2; exit }')
    [ -n "$identity" ] || fail "The certificate isn't a Developer ID Application one of this team"
    sign=(codesign --force --timestamp --sign "$identity" --keychain "$keychain")
}
certified=true hardened=(--options runtime) valid=(-v)
if [ "$trial" = true ] && [ -z "${MACOS_CERTIFICATE_P12_BASE64:-}" ]; then
    certified=false sign=(codesign --force --sign -) hardened=()
elif [ "$trial" = true ]; then
    valid=()
    certificate
else
    for name in MACOS_CERTIFICATE_P12_BASE64 MACOS_CERTIFICATE_PASSWORD APPLE_TEAM_ID \
        APP_STORE_CONNECT_KEY_ID APP_STORE_CONNECT_ISSUER_ID APP_STORE_CONNECT_KEY_BASE64; do
        [ -n "${!name:-}" ] || fail "$name isn't set"
    done
    certificate
    decode APP_STORE_CONNECT_KEY_BASE64 "$keys/AuthKey.p8"
    notary=(--key "$keys/AuthKey.p8" --key-id "$APP_STORE_CONNECT_KEY_ID" --issuer "$APP_STORE_CONNECT_ISSUER_ID")
fi

# 3. Signed: the server, then the app, which has one program and no frameworks.
#    Each needs the time from Apple's own server.
sign_it() {
    ! "${sign[@]}" "$@" 2>"$keys/said.txt" || return 0
    cat "$keys/said.txt" >&2
    ! no_answer "$keys/said.txt" || silent "the time for $(basename "${*: -1}")"
    fail "$(basename "${*: -1}") can't be signed"
}
sign_it ${hardened[@]+"${hardened[@]}"} --identifier com.hallofworlds.server "$server"
sign_it ${hardened[@]+"${hardened[@]}"} "$app"

# 4. Apple's notary, for both in one zip. Its answer is stapled to the app, so
#    that it opens offline too. A lone program can't hold one.
status_of() { plutil -extract status raw - <<<"$1" 2>/dev/null || echo "no answer"; }
notarize() {
    local answer id status name
    name=$(basename "$1")
    echo "Waiting for Apple: $name"
    # Refused is an answer too, so its exit code isn't enough
    answer=$(xcrun notarytool submit "$1" "${notary[@]}" --wait --timeout 1h --output-format json 2>"$keys/said.txt") || true
    status=$(status_of "$answer")
    id=$(plutil -extract id raw - <<<"$answer" 2>/dev/null) || id=
    # The hour is up, or the connection broke while waiting: what is it now?
    if [ -n "$id" ] && ! grep -qxE "Accepted|Invalid|Rejected" <<<"$status"; then
        answer+=$(xcrun notarytool info "$id" "${notary[@]}" --output-format json 2>>"$keys/said.txt" | tee "$keys/info.txt") || true
        status=$(status_of "$(cat "$keys/info.txt")")
    fi
    echo "$answer" >>"$keys/said.txt"
    cat "$keys/said.txt" >&2
    case $status in
    Accepted) return 0 ;;
    "In Progress") silent "it is still looking at $name" ;;
    Invalid | Rejected) xcrun notarytool log "$id" "${notary[@]}" || true ;;
    *) ! no_answer "$keys/said.txt" || silent "$name" ;;
    esac
    fail "Apple didn't notarize $name: $status"
}
# `staple` or `validate`. Both ask Apple, and its answer can take a moment to
# be there to fetch
stapler() {
    local try
    for try in 1 2 3; do
        [ "$try" = 1 ] || sleep "${STAPLE_PAUSE:-60}"
        ! xcrun stapler "$1" "$2" >"$keys/said.txt" 2>&1 || return 0
    done
    cat "$keys/said.txt" >&2
    if no_answer "$keys/said.txt" || grep -qE "Record not found|not find base64 encoded ticket" "$keys/said.txt"; then
        silent "$1 $(basename "$2")"
    fi
    fail "stapler refuses to $1 $(basename "$2")"
}
if [ "$trial" != true ]; then
    ditto -c -k --sequesterRsrc --keepParent "$contents" "$work/contents.zip"
    notarize "$work/contents.zip"
    stapler staple "$app"
fi

# 5. The .dmg: both, with a link to Applications, then the same for it.
ln -s /Applications "$contents/Applications"
hdiutil create -quiet -volname "Hall of Worlds" -fs HFS+ -format UDZO -ov -srcfolder "$contents" "$dmg"
[ "$certified" = false ] || sign_it "$dmg"
if [ "$trial" != true ]; then
    notarize "$dmg"
    stapler staple "$dmg"
fi

# 6. As a player's Mac will judge it. The answers name the certificate's
#    holder, so only what is wrong is said.
codesign --verify --deep --strict "$app" && codesign --verify --strict "$server" || fail "A signature isn't whole"
if [ "$certified" = true ]; then
    # Only Apple's own certificates give a team
    team="TeamIdentifier=$APPLE_TEAM_ID"
    [ "$trial" != true ] || team=TeamIdentifier=
    for signed in "$app" "$server"; do
        about=$(codesign --display --verbose=2 "$signed" 2>&1)
        for wanted in "Authority=Developer ID Application: " "$team" "Timestamp=" "(runtime)"; do
            grep -qF "$wanted" <<<"$about" || fail "$(basename "$signed") was signed without ${wanted%%=*}"
        done
    done
fi
if [ "$trial" != true ]; then
    accepted() {
        local said
        said=$(spctl --assess -vv "$@" 2>&1) || fail "Gatekeeper refuses $(basename "${*: -1}")"
        grep -q "source=Notarized Developer ID" <<<"$said" || fail "$(basename "${*: -1}") isn't notarized"
    }
    accepted --type execute "$app"
    accepted --type open --context context:primary-signature "$dmg"
    stapler validate "$app"
    stapler validate "$dmg"
fi
umask 022
cp "$dmg" "$result"
echo "Made: $result"
