#!/usr/bin/env bash
# Signs the app with Everpane's own keys, on one's own machine. On GitHub, aluminous/actions does the same. usage: sign.sh FILE.apk|FILE.aab ...
# Writes FILE-signed.apk or FILE-signed.aab beside each, and checks it. Needs a JDK, and for an .apk ANDROID_HOME with build-tools.
# An .apk gets the key of the app itself, as Google Play gives it to phones; an .aab the key that Play knows its sender by.
set -euo pipefail

die() { echo "sign.sh: $*" >&2; exit 1; }
[ $# -gt 0 ] || die "usage: sign.sh FILE.apk|FILE.aab ..."
keys=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/keys
store=$keys/everpane.p12
[ -s "$keys/signing.env" ] && [ -s "$store" ] || die "the keys are not there. Run: git secret reveal"
STORE_PASSWORD=$(sed -n 's/^STORE_PASSWORD=//p' "$keys/signing.env")
[ -n "$STORE_PASSWORD" ] || die "no STORE_PASSWORD in $keys/signing.env"
export STORE_PASSWORD # the tools read it from here, so that it is in no command's arguments

# the SHA-256 of a key's certificate, in small letters without colons
fingerprint() { keytool -list -v -keystore "$store" -storepass:env STORE_PASSWORD -alias "$1" | sed -n 's/^.*SHA256: *//p' | head -n 1 | tr -d ':' | tr 'A-F' 'a-f'; }

for file in "$@"; do
  [ -f "$file" ] || die "no such file: $file"
  case $file in *.apk) kind=apk alias=everpane-signing ;; *.aab) kind=aab alias=everpane-upload ;; *) die "neither .apk nor .aab: $file" ;; esac
  signed=${file%.*}-signed.$kind
  want=$(fingerprint "$alias")
  [ ${#want} = 64 ] || die "no key $alias in $store"
  rm -f "$signed"
  trap 'rm -f "$signed"' EXIT # nothing that failed stays behind

  if [ $kind = apk ]; then
    version=$(ls "${ANDROID_HOME:?set it to the Android SDK}/build-tools" | grep -E '^[0-9]+(\.[0-9]+)*$' | sort -V | tail -n 1) || die "no build-tools in $ANDROID_HOME"
    apksigner=$ANDROID_HOME/build-tools/$version/apksigner
    "$apksigner" sign --ks "$store" --ks-key-alias "$alias" --ks-pass env:STORE_PASSWORD --v4-signing-enabled false --out "$signed" "$file"
    # exactly one signer, and it is this key
    got=$("$apksigner" verify --print-certs "$signed" | sed -n 's/^.*certificate SHA-256 digest: *//p' | sort -u)
  else
    jarsigner -keystore "$store" -storepass:env STORE_PASSWORD -sigalg SHA256withRSA -digestalg SHA-256 -signedjar "$signed" "$file" "$alias" >/dev/null
    # -strict, as jarsigner otherwise also passes a file that is signed only in part, or with another key. One not signed at all it passes even so; the check below does not
    jarsigner -verify -strict -keystore "$store" -storepass:env STORE_PASSWORD "$signed" "$alias" >/dev/null || die "the signature is not right: $signed"
    got=$(keytool -printcert -jarfile "$signed" | sed -n 's/^.*SHA256: *//p' | sort -u | tr -d ':' | tr 'A-F' 'a-f')
  fi
  [ "$got" = "$want" ] || die "signed by another key than $alias: $signed"
  trap - EXIT
  echo "$signed"
  echo "  $alias, SHA-256 $want"
done
