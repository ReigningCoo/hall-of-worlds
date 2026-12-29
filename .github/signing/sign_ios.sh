#!/bin/bash
# Signs the iPhone's and iPad's app, has Apple check it, and sends it to
# TestFlight when it is being published:
#   sign_ios.sh <unsigned.tar.gz> <list.txt> <output folder> <test|publish>
# Reads IOS_CERTIFICATE_P12_BASE64, IOS_CERTIFICATE_PASSWORD, IOS_PROFILE_BASE64,
# IOS_TEAM_ID and the three APP_STORE_CONNECT_... variables, and the night's
# VERSION. IOS_TRIAL=true leaves Apple out, to try the rest: it signs with a
# made-up certificate and profile if they are given, or else with none.
set -euo pipefail
archive=$1 list=$2 output=$3 mode=$4
trial=${IOS_TRIAL:-false}
bundle=com.hallofworlds.game
fail() { echo "::error::$1"; exit 1; }
. "$(dirname "$0")/silence.sh"
[ "$mode" = test ] || [ "$mode" = publish ] || fail "Neither test nor publish: $mode"
mkdir -p "$output"

umask 077
keys=$(mktemp -d)
work=$(mktemp -d)
keychain=$keys/signing.keychain-db
api_key=
tidy() {
    security delete-keychain "$keychain" 2>/dev/null || true
    [ -z "$api_key" ] || rm -f "$api_key"
    rm -rf "$keys" "$work"
}
trap tidy EXIT
contents=$work/contents
app="$contents/Hall of Worlds.app"
program="Hall of Worlds.app/Hall of Worlds"

# What a tool says can name the certificate's holder, so it isn't shown
quietly() { "$@" >"$keys/said.txt" 2>&1; }

# A line for each file of a folder, as in the list beside the archive
listed() {
    (cd "$1" && find . -type f -print0 | while IFS= read -r -d '' file; do
        echo "$(stat -f %Lp "$file") $(shasum -a 256 <"$file" | cut -d' ' -f1) ${file#./}"
    done) | LC_ALL=C sort
}

# 1. Unpacked: this game for iPhones, at this version, not signed, each file as
#    in the list.
[[ "${VERSION:-}" =~ ^v([0-9]+)\.([0-9]+)\.([0-9]+)(-test[0-9]*)?$ ]] || fail "The version isn't like v0.2.0"
version=${BASH_REMATCH[1]}.${BASH_REMATCH[2]}.${BASH_REMATCH[3]}
umask 022
mkdir "$contents"
tar -xzf "$archive" -C "$contents"
[ "$(ls -A "$contents")" = "Hall of Worlds.app" ] || fail "Something else is in the archive"
[ -z "$(find "$contents" ! -type f ! -type d)" ] || fail "A link is in the archive"
listed "$contents" >"$work/before.txt"
LC_ALL=C sort "$list" | cmp -s - "$work/before.txt" || fail "The app isn't what its list says"
said() { plutil -extract "$1" raw "$app/Info.plist"; }
[ "$(said CFBundleIdentifier)" = "$bundle" ] || fail "The app isn't this game"
[ "$(said CFBundleExecutable)" = "Hall of Worlds" ] || fail "The app starts another program"
[ "$(said CFBundleShortVersionString)" = "$version" ] || fail "The app's own version isn't $version"
[ "$(said DTPlatformName)" = iphoneos ] || fail "The app isn't for iPhones"
[ "$(lipo -archs "$contents/$program")" = arm64 ] || fail "The program isn't for iPhones alone"
! quietly codesign --display "$app" || fail "The app is signed already"
umask 077

# 2. The certificate, in a keychain of its own.
decode() { tr -d ' \t\r\n' <<<"${!1}" | base64 --decode >"$2" 2>/dev/null || fail "$1 isn't base64"; }
certificate() {
    local pass line
    local -a others=()
    pass=$(openssl rand -hex 24)
    security create-keychain -p "$pass" "$keychain"
    security set-keychain-settings -lut 21600 "$keychain"
    security unlock-keychain -p "$pass" "$keychain"
    decode IOS_CERTIFICATE_P12_BASE64 "$keys/certificate.p12"
    quietly security import "$keys/certificate.p12" -P "$IOS_CERTIFICATE_PASSWORD" -A -t cert -f pkcs12 \
        -k "$keychain" || fail "IOS_CERTIFICATE_PASSWORD doesn't open the certificate"
    rm "$keys/certificate.p12"
    quietly security set-key-partition-list -S apple-tool:,apple: -s -k "$pass" "$keychain" ||
        fail "codesign can't be let use the certificate"
    # First in the list codesign searches, keeping the others
    while IFS= read -r line; do
        others+=("$(sed 's/^ *"//; s/"$//' <<<"$line")")
    done < <(security list-keychains -d user)
    security list-keychains -d user -s "$keychain" ${others[@]+"${others[@]}"}
    # Its name is the holder's, so only its number is kept. A made-up one is
    # never valid (-v)
    identity=$(security find-identity ${valid[@]+"${valid[@]}"} -p codesigning "$keychain" |
        awk -v team="($IOS_TEAM_ID)\"" 'index($0, "\"Apple Distribution: ") && index($0, team) { print $2; exit }')
    [ -n "$identity" ] || fail "The certificate isn't an Apple Distribution one of this team"
}

# 3. The profile: for this game, this team, this certificate and the App Store.
profile() {
    local index=0 one found=
    decode IOS_PROFILE_BASE64 "$keys/profile"
    quietly security cms -D -i "$keys/profile" -o "$keys/profile.plist" || fail "IOS_PROFILE_BASE64 isn't a profile"
    allows() { plutil -extract "$1" raw "$keys/profile.plist" 2>/dev/null; }
    [ "$(allows TeamIdentifier.0)" = "$IOS_TEAM_ID" ] || fail "The profile is another team's"
    [ "$(allows Entitlements.application-identifier)" = "$IOS_TEAM_ID.$bundle" ] || fail "The profile is for another app"
    [ "$(allows Entitlements.get-task-allow)" = false ] || fail "The profile is for developing"
    [ "$(allows Entitlements.beta-reports-active)" = true ] || fail "The profile isn't for TestFlight"
    ! allows ProvisionedDevices >/dev/null || fail "The profile is for some devices, not the App Store"
    [[ "$(allows ExpirationDate)" > "$(date -u +%Y-%m-%dT%H:%M:%SZ)" ]] || fail "The profile has expired"
    while one=$(allows "DeveloperCertificates.$index"); do
        one=$(base64 --decode <<<"$one" | shasum -a 1 | cut -d' ' -f1 | tr a-f A-F)
        [ "$one" != "$identity" ] || found=yes
        index=$((index + 1))
    done
    [ -n "$found" ] || fail "The profile is for another certificate"
    install -m 644 "$keys/profile" "$app/embedded.mobileprovision"

    # What Xcode gives an app for the App Store that asks for nothing more
    cat >"$keys/entitlements.plist" <<END
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>application-identifier</key><string>$IOS_TEAM_ID.$bundle</string>
<key>com.apple.developer.team-identifier</key><string>$IOS_TEAM_ID</string>
<key>beta-reports-active</key><true/>
<key>get-task-allow</key><false/>
</dict></plist>
END
}

# 4. Signed: one program, with no frameworks.
certified=true valid=(-v)
if [ "$trial" = true ] && [ -z "${IOS_CERTIFICATE_P12_BASE64:-}" ]; then
    certified=false sign=(codesign --force --sign -)
elif [ "$trial" = true ]; then
    valid=()
else
    for name in IOS_CERTIFICATE_P12_BASE64 IOS_CERTIFICATE_PASSWORD IOS_PROFILE_BASE64 IOS_TEAM_ID \
        APP_STORE_CONNECT_KEY_ID APP_STORE_CONNECT_ISSUER_ID APP_STORE_CONNECT_KEY_BASE64; do
        [ -n "${!name:-}" ] || fail "$name isn't set"
    done
    [[ "$APP_STORE_CONNECT_KEY_ID" =~ ^[A-Za-z0-9]+$ ]] || fail "APP_STORE_CONNECT_KEY_ID isn't a key's id"
fi
if [ "$certified" = true ]; then
    [[ "$IOS_TEAM_ID" =~ ^[A-Z0-9]+$ ]] || fail "IOS_TEAM_ID isn't a team's id"
    certificate
    profile
    sign=(codesign --force --timestamp --generate-entitlement-der --entitlements "$keys/entitlements.plist"
        --sign "$identity" --keychain "$keychain")
fi
# It needs the time from Apple's own server
sign_it() {
    ! quietly "${sign[@]}" "$1" || return 0
    ! no_answer "$keys/said.txt" || silent "the time for the app"
    fail "codesign can't sign the app"
}
umask 022
sign_it "$app"

# 5. The .ipa, unpacked again: signing changed the program and added its seal
#    and the profile, and nothing else.
mkdir "$work/ipa" "$work/again"
ditto --norsrc --noextattr "$app" "$work/ipa/Payload/Hall of Worlds.app"
ipa=$work/hall-of-worlds.ipa
ditto -c -k --norsrc --noextattr --keepParent "$work/ipa/Payload" "$ipa"
ditto -x -k "$ipa" "$work/again"
[ "$(ls -A "$work/again")" = Payload ] || fail "Something else is in the .ipa"
[ -z "$(find "$work/again" ! -type f ! -type d)" ] || fail "A link is in the .ipa"
wanted=("Hall of Worlds.app/_CodeSignature/CodeResources" "$program")
[ "$certified" = false ] || wanted=("${wanted[@]}" "Hall of Worlds.app/embedded.mobileprovision")
listed "$work/again/Payload" >"$work/after.txt"
grep -vx "[0-7]* [0-9a-f]* $program" "$work/before.txt" | LC_ALL=C sort >"$work/kept.txt"
for name in "${wanted[@]}"; do
    [ "$(cut -d' ' -f3- "$work/after.txt" | grep -cxF "$name")" = 1 ] || fail "Not in the .ipa: $name"
done
cut -d' ' -f3- "$work/after.txt" | grep -nxF "$(printf '%s\n' "${wanted[@]}")" | sed 's/:.*/d/' >"$work/drop.sed"
sed -f "$work/drop.sed" "$work/after.txt" | cmp -s - "$work/kept.txt" || fail "Signing changed something else in the app"

# 6. The signature, in what will be sent.
signed="$work/again/Payload/Hall of Worlds.app"
quietly codesign --verify --deep --strict "$signed" || fail "The signature isn't whole"
if [ "$certified" = true ]; then
    # Only Apple's own certificates give a team
    team="TeamIdentifier=$IOS_TEAM_ID"
    [ "$trial" != true ] || team=TeamIdentifier=
    about=$(codesign --display --verbose=2 "$signed" 2>&1)
    for part in "Identifier=$bundle" "Authority=Apple Distribution: " "$team" "Timestamp="; do
        grep -qF "$part" <<<"$about" || fail "The app was signed without ${part%%=*}"
    done
fi
cp "$ipa" "$output/"
echo "Signed: version $(said CFBundleShortVersionString), build $(said CFBundleVersion)"
if [ "$trial" = true ]; then exit; fi

# 7. Apple. altool finds its key by name, in this folder only. It can fail and
#    still end with 0, so it must also say that it worked. An upload that isn't
#    answered may have arrived, so that is never one to try again.
umask 077
mkdir -p ~/.appstoreconnect/private_keys
api_key=~/.appstoreconnect/private_keys/AuthKey_$APP_STORE_CONNECT_KEY_ID.p8
decode APP_STORE_CONNECT_KEY_BASE64 "$api_key"
# Whether Apple refuses it as it has this very build number, from a try whose
# answer was lost. Then its check says so already. A higher one is another build.
sent_before() {
    [ "$mode" = publish ] && grep -qF ENTITY_ERROR.ATTRIBUTE.INVALID.DUPLICATE "$keys/said.txt" &&
        sed -nE 's/.*previousBundleVersion"? *[:=] *"?([0-9.]+)"?;? *$/\1/p' "$keys/said.txt" |
        grep -xF "$(said CFBundleVersion)" >/dev/null
}
apple() {
    local worked=VERIFY
    [ "$1" != --upload-app ] || worked=UPLOAD
    quietly xcrun altool "$1" --type ios --file "$ipa" \
        --apiKey "$APP_STORE_CONNECT_KEY_ID" --apiIssuer "$APP_STORE_CONNECT_ISSUER_ID" &&
        grep -qE "$worked( '.*')? SUCCEEDED" "$keys/said.txt" && return
    if sent_before; then
        echo "Apple has this build already, so it was sent before: $(said CFBundleVersion)"
        exit
    fi
    # Only the names and numbers of its errors
    grep -oE 'ITMS-[0-9]+|\b[A-Z]+(_[A-Z]+)+(\.[A-Z_]+)*\b|\([0-9]{4,5}\)' "$keys/said.txt" | sort -u || true
    if [ "$1" = --validate-app ] && ! grep -qE 'ITMS-[0-9]' "$keys/said.txt" && no_answer "$keys/said.txt"; then
        silent "its check of the app"
    fi
    fail "$2"
}
# The check, then the upload
apple --validate-app "Apple's check refuses the app"
echo "Apple's check passed"
if [ "$mode" = publish ]; then
    apple --upload-app "Apple didn't take the app"
    echo "Sent to TestFlight: it shows there once Apple has processed it"
fi
