#!/bin/bash
# Builds the wallpaper app: android/build.sh [arm64-v8a|x86_64] [cargo profile] -> android/out/Archipelago-<abi>.apk
# Needs ANDROID_HOME (platform 36, build-tools 36, one NDK), a JDK and the matching Rust target.
set -e
cd "$(dirname "$0")"; . ./env.sh
ABI=${1:-arm64-v8a}; PROFILE=${2:-release}
case $ABI in arm64-v8a) T=aarch64-linux-android;; x86_64) T=x86_64-linux-android;; *) echo "no such kind of phone: $ABI"; exit 1;; esac
export CARGO_TARGET_DIR=$(realpath -m "${CARGO_TARGET_DIR:-../target}")
BT="$ANDROID_HOME/build-tools/36.0.0"; JAR="$ANDROID_HOME/platforms/android-36/android.jar"; O=out/$ABI
rm -rf "$O"; mkdir -p "$O"/{res,classes,dex,apk/lib/$ABI}
(cd .. && cargo build -q --profile $PROFILE -p archipelago-android --target $T)
cp "$CARGO_TARGET_DIR/$T/$PROFILE/libarchipelago_android.so" "$O/apk/lib/$ABI/"
"$BT/aapt2" compile --dir res -o "$O/res.zip"
"$BT/aapt2" link -o "$O/base.apk" -I "$JAR" --manifest AndroidManifest.xml --java "$O/gen" --min-sdk-version 30 --target-sdk-version 36 --version-code "$(cat version)" --version-name "0.$(cat version)" "$O/res.zip"
javac -nowarn -encoding UTF-8 --release 17 -cp "$JAR" -d "$O/classes" $(find java "$O/gen" -name '*.java')
"$BT/d8" --release --min-api 30 --lib "$JAR" --output "$O/dex" $(find "$O/classes" -name '*.class')
cp "$O/base.apk" "$O/raw.apk"; (cd "$O/dex" && zip -q ../raw.apk classes.dex); (cd "$O/apk" && zip -q -0 -r ../raw.apk lib)
"$BT/zipalign" -f -P 16 4 "$O/raw.apk" "$O/aligned.apk"
[ -f test.keystore ] || keytool -genkeypair -keystore test.keystore -storepass archipelago -alias test -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Archipelago test"
"$BT/apksigner" sign --ks test.keystore --ks-pass pass:archipelago --out "out/Archipelago-$ABI.apk" "$O/aligned.apk"
ls -l "out/Archipelago-$ABI.apk"
