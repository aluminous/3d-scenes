# Points cargo at the Android compilers. Needs ANDROID_HOME with one NDK in it.
NDK=$(ls -d "$ANDROID_HOME"/ndk/* | tail -1); B=$(ls -d "$NDK"/toolchains/llvm/prebuilt/*/bin | head -1)
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$B/aarch64-linux-android30-clang" CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$B/x86_64-linux-android30-clang"
export CC_aarch64_linux_android="$B/aarch64-linux-android30-clang" CC_x86_64_linux_android="$B/x86_64-linux-android30-clang" AR_aarch64_linux_android="$B/llvm-ar" AR_x86_64_linux_android="$B/llvm-ar"
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,defs"
