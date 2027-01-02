#!/bin/bash
# Signs the Android app: android.sh <unsigned.apk> <signed.apk>
# The key comes from the four ANDROID_... variables. BUILD_TOOLS is the folder
# of Android's build-tools, GitHub's own unless given. VERSION is the night's.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
unsigned=$1 signed=$2
tools=${BUILD_TOOLS:-${ANDROID_HOME:?}/build-tools/36.0.0}
fail() { echo "::error::$1"; exit 1; }
for name in ANDROID_KEYSTORE_BASE64 ANDROID_KEYSTORE_PASSWORD ANDROID_KEY_ALIAS ANDROID_KEY_PASSWORD; do
    [ -n "${!name:-}" ] || fail "$name isn't set"
done

# 1. It is this game at this version, and nobody has signed it. Android's own
#    number is made of the version's three, so that it always rises.
[[ "${VERSION:-}" =~ ^v([0-9]+)\.([0-9]+)\.([0-9]+)(-test[0-9]*)?$ ]] || fail "The version isn't like v0.2.0"
name=${BASH_REMATCH[1]}.${BASH_REMATCH[2]}.${BASH_REMATCH[3]}
code=$((10#${BASH_REMATCH[1]} * 1000000 + 10#${BASH_REMATCH[2]} * 1000 + 10#${BASH_REMATCH[3]}))
if "$tools/apksigner" verify "$unsigned" >/dev/null 2>&1; then fail "The app is signed already"; fi
about=$("$tools/aapt2" dump badging "$unsigned")
for wanted in "^package: name='com\.hallofworlds\.game' " "^(minSdkVersion|sdkVersion):'31'" "^native-code: 'arm64-v8a'\$"; do
    grep -qE "$wanted" <<<"$about" || fail "The app isn't the one expected: $wanted"
done
grep -qF " versionCode='$code' versionName='$name'" <<<"$about" || fail "The app's own version isn't $name ($code)"
if grep -q "^application-debuggable" <<<"$about"; then fail "The app is one for debugging"; fi
if grep -q "^testOnly=" <<<"$about"; then fail "The app is one for tests, which phones refuse"; fi
"$tools/zipalign" -c -P 16 4 "$unsigned" >/dev/null || fail "The app isn't aligned"

# 2. Signed. The key is only ever in a folder of its own, which goes at the end.
umask 077
keys=$(mktemp -d)
trap 'rm -rf "$keys"' EXIT
tr -d ' \t\r\n' <<<"$ANDROID_KEYSTORE_BASE64" | base64 --decode >"$keys/release.keystore" 2>/dev/null ||
    fail "ANDROID_KEYSTORE_BASE64 isn't base64"
# Only the signature Android 12 and newer goes by. The oldest kind would add
# files to the app, named after the key. Nothing in the app may move either.
"$tools/apksigner" sign --v1-signing-enabled false --v2-signing-enabled false --v3-signing-enabled true \
    --alignment-preserved true \
    --ks "$keys/release.keystore" --ks-key-alias "$ANDROID_KEY_ALIAS" \
    --ks-pass env:ANDROID_KEYSTORE_PASSWORD --key-pass env:ANDROID_KEY_PASSWORD \
    --out "$signed" "$unsigned" || fail "The app couldn't be signed"
rm -rf "$keys"

# 3. Whole, still aligned, by the key every version is signed with (or phones
#    refuse the update), and holding what it held before.
"$tools/zipalign" -c -P 16 4 "$signed" >/dev/null || fail "The signed app isn't aligned"
print=$("$tools/apksigner" verify --print-certs "$signed" | sed -n 's/^.*certificate SHA-256 digest: //p')
[ "$(wc -w <<<"$print")" = 1 ] || fail "The signed app hasn't one signer"
wanted=$(grep -v '^#' "${KEY_FILE:-$here/android-key.txt}" | tr -d ' \r\n')
[ "$print" = "$wanted" ] || fail "Signed by another key than android-key.txt says: $print"
# Anybody can read the certificate in the app, so it says this and no more: no
# person, place or country
who=$("$tools/apksigner" verify --print-certs "$signed" | sed -n 's/^.*certificate DN: //p')
[ "$who" = "CN=Hall of Worlds, O=Reigning Coo" ] || fail "The key's certificate says more, or else, than it should"
python3 "$here/same_apk.py" "$unsigned" "$signed" || fail "Signing changed what is in the app"
echo "Signed: $signed"
