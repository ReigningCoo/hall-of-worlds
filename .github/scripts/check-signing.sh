#!/bin/bash
# Checks a signing certificate's secrets in seconds, before the long compile
# that would only then find them wrong (the first signed Mac build compiled
# for about 80 minutes before `security import` refused the password). Run
# by the Build and Nightly workflows on their macOS runners, as the first
# step of the Mac and iOS jobs. A plain script, not an xtask command, so
# nothing has to be compiled first.
#
#   check-signing.sh macos
#     MACOS_CERTIFICATE_P12_BASE64, MACOS_CERTIFICATE_PASSWORD and
#     IOS_TEAM_ID: the .p12 decodes, the password opens it (imported into a
#     throwaway keychain, as `cargo xtask package` does) and it holds the
#     team's Developer ID Application identity.
#   check-signing.sh ios
#     IOS_CERTIFICATE_P12_BASE64 and IOS_CERTIFICATE_PASSWORD: the .p12
#     decodes and the password opens it (as `cargo xtask package-ios`).
#
# With none of the secrets set (a fork, or a run without them) it says so
# and passes: unsigned builds go on as before. Only some set fails, as the
# build would. Never prints the password or the certificate.
set -euo pipefail

case "${1:-}" in
macos) prefix=MACOS names=(MACOS_CERTIFICATE_P12_BASE64 MACOS_CERTIFICATE_PASSWORD IOS_TEAM_ID) ;;
ios) prefix=IOS names=(IOS_CERTIFICATE_P12_BASE64 IOS_CERTIFICATE_PASSWORD) ;;
*)
    echo "usage: check-signing.sh macos|ios" >&2
    exit 2
    ;;
esac
p12_name=${prefix}_CERTIFICATE_P12_BASE64
password_name=${prefix}_CERTIFICATE_PASSWORD
advice="re-export the .p12 with 3DES/SHA-1 and set both secrets again"

fail() {
    echo "::error title=Signing secrets::$1"
    exit 1
}

missing=()
for name in "${names[@]}"; do
    [ -n "${!name:-}" ] || missing+=("$name")
done
if [ ${#missing[@]} -eq ${#names[@]} ]; then
    echo "No $prefix signing secrets: nothing to check, the build is unsigned"
    exit 0
fi
if [ ${#missing[@]} -gt 0 ]; then
    fail "secrets missing: ${missing[*]} (set all of ${names[*]}, or none)"
fi

folder=$(mktemp -d)
keychain="$folder/check.keychain-db"
trap 'security delete-keychain "$keychain" 2>/dev/null || true; rm -rf "$folder"' EXIT

printf '%s' "${!p12_name}" | tr -d ' \t\r\n' | base64 --decode >"$folder/certificate.p12" 2>/dev/null ||
    fail "$p12_name isn't base64: $advice"

# Only this check ever opens it, and it is deleted at the end.
keychain_password=$(uuidgen)
security create-keychain -p "$keychain_password" "$keychain"
security unlock-keychain -p "$keychain_password" "$keychain"
if ! security import "$folder/certificate.p12" -P "${!password_name}" -A -t cert -f pkcs12 \
    -k "$keychain" >/dev/null 2>"$folder/import.txt"; then
    fail "$password_name doesn't open $p12_name ($(tr '\n' ' ' <"$folder/import.txt")): $advice"
fi
rm -f "$folder/certificate.p12"

if [ "$prefix" = MACOS ]; then
    team=$(printf '%s' "$IOS_TEAM_ID" | tr -d ' \t\r\n')
    if ! security find-identity -p codesigning "$keychain" |
        grep -F "\"Developer ID Application: " | grep -qF "($team)\""; then
        fail "$p12_name opens but holds no Developer ID Application identity for team $team (IOS_TEAM_ID): export that certificate with its private key, then $advice"
    fi
fi

echo "$p12_name opens with $password_name: signing secrets look right"
