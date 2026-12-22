# Native build failure
```
ANDROID_HOME=/usr/local/lib/android/sdk NDK_HOME=/usr/local/lib/android/sdk/ndk/29.0.13846066
/usr/local/lib/android/sdk/build-tools:
34.0.0
35.0.0
35.0.1
36.0.0
36.1.0
37.0.0

/usr/local/lib/android/sdk/ndk:
27.3.13750724
29.0.13846066
29.0.14206865
30.0.16248370

/usr/local/lib/android/sdk/platforms:
android-34
android-34-ext10
android-34-ext11
android-34-ext12
android-34-ext8
android-35
android-35-ext14
android-35-ext15
android-36
android-36-ext18
android-36-ext19
android-36.1
android-37.0
android-37.1
android-37.2
android-37.2-beta1
android-37.2-beta2
android-37.2-beta3
android-37.2-ext25
android-38.0-beta1
Already configuring "src/main.rs"
Using package `holostore-native` in `/home/runner/work/holo-store/holo-store/native/Cargo.toml`
Warning: Environment variable ANDROID_SDK_ROOT is deprecated (https://developer.android.com/studio/command-line/variables#envar). It will be used until it is unset and replaced by ANDROID_HOME.

thread 'main' (3463) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cargo-apk-0.10.0/src/apk.rs:83:13:
version_name should not be set in TOML
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
