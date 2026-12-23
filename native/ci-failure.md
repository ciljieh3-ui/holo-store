# CI failure log

```
[1m[94m292[0m [1m[94m|[0m                 .stroke(Stroke::new(1.0, BORDER))
    [1m[94m|[0m                                     [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/pages_c.rs:339:37
    [1m[94m|[0m
[1m[94m339[0m [1m[94m|[0m                 .stroke(Stroke::new(1.0, BORDER2))
    [1m[94m|[0m                                     [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/pages_c.rs:370:33
    [1m[94m|[0m
[1m[94m370[0m [1m[94m|[0m             .stroke(Stroke::new(1.0, BORDER))
    [1m[94m|[0m                                 [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/pages_c.rs:395:53
    [1m[94m|[0m
[1m[94m395[0m [1m[94m|[0m [1m[94m...[0m                   .stroke(Stroke::new(1.0, if active { TEXT } else { BORDER }))
    [1m[94m|[0m                                           [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/pages_c.rs:443:45
    [1m[94m|[0m
[1m[94m443[0m [1m[94m|[0m                         .stroke(Stroke::new(1.0, BORDER2))
    [1m[94m|[0m                                             [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/pages_c.rs:463:61
    [1m[94m|[0m
[1m[94m463[0m [1m[94m|[0m [1m[94m...[0m                   .stroke(Stroke::new(1.0, BORDER2))
    [1m[94m|[0m                                           [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/pages_c.rs:475:45
    [1m[94m|[0m
[1m[94m475[0m [1m[94m|[0m                         .stroke(Stroke::new(1.0, BORDER2))
    [1m[94m|[0m                                             [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/pages_c.rs:553:37
    [1m[94m|[0m
[1m[94m553[0m [1m[94m|[0m                 .stroke(Stroke::new(1.0, BORDER))
    [1m[94m|[0m                                     [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/pages_c.rs:586:45
    [1m[94m|[0m
[1m[94m586[0m [1m[94m|[0m                         .stroke(Stroke::new(1.0, BORDER))
    [1m[94m|[0m                                             [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:45:47
   [1m[94m|[0m
[1m[94m45[0m [1m[94m|[0m     style.visuals.window_stroke = Stroke::new(1.0, BORDER2);
   [1m[94m|[0m                                               [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:46:66
   [1m[94m|[0m
[1m[94m46[0m [1m[94m|[0m     style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
   [1m[94m|[0m                                                                  [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:47:66
   [1m[94m|[0m
[1m[94m47[0m [1m[94m|[0m     style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
   [1m[94m|[0m                                                                  [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:51:60
   [1m[94m|[0m
[1m[94m51[0m [1m[94m|[0m     style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER2);
   [1m[94m|[0m                                                            [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:52:60
   [1m[94m|[0m
[1m[94m52[0m [1m[94m|[0m     style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
   [1m[94m|[0m                                                            [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:56:59
   [1m[94m|[0m
[1m[94m56[0m [1m[94m|[0m     style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, TEXT2);
   [1m[94m|[0m                                                           [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:57:59
   [1m[94m|[0m
[1m[94m57[0m [1m[94m|[0m     style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
   [1m[94m|[0m                                                           [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:61:58
   [1m[94m|[0m
[1m[94m61[0m [1m[94m|[0m     style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
   [1m[94m|[0m                                                          [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:64:50
   [1m[94m|[0m
[1m[94m64[0m [1m[94m|[0m     style.visuals.selection.stroke = Stroke::new(1.0, TEXT);
   [1m[94m|[0m                                                  [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:65:52
   [1m[94m|[0m
[1m[94m65[0m [1m[94m|[0m     style.visuals.text_cursor.stroke = Stroke::new(2.0, TEXT);
   [1m[94m|[0m                                                    [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `2.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:137:35
    [1m[94m|[0m
[1m[94m137[0m [1m[94m|[0m         (CARD2, TEXT, Stroke::new(1.0, BORDER2))
    [1m[94m|[0m                                   [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:159:29
    [1m[94m|[0m
[1m[94m159[0m [1m[94m|[0m         .stroke(Stroke::new(1.0, BORDER))
    [1m[94m|[0m                             [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:186:29
    [1m[94m|[0m
[1m[94m186[0m [1m[94m|[0m         .stroke(Stroke::new(1.0, BORDER))
    [1m[94m|[0m                             [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1mSome errors have detailed explanations: E0425, E0599.[0m
[1mFor more information about an error, try `rustc --explain E0425`.[0m
[1m[33mwarning[0m: `holostore-native` (lib) generated 72 warnings
[1m[91merror[0m: could not compile `holostore-native` (lib) due to 2 previous errors; 72 warnings emitted
Error: Command `AR_aarch64-linux-android=/usr/local/lib/android/sdk/ndk/29.0.13846066/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-ar CARGO_ENCODED_RUSTFLAGS=-Clink-arg=--target=aarch64-linux-android26\u{1f}-L\u{1f}/home/runner/work/holo-store/holo-store/native/target/cargo-apk-temp-extra-link-libraries CARGO_TARGET_AARCH64_LINUX_ANDROID_AR=/usr/local/lib/android/sdk/ndk/29.0.13846066/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-ar CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=/usr/local/lib/android/sdk/ndk/29.0.13846066/toolchains/llvm/prebuilt/linux-x86_64/bin/clang CC_aarch64-linux-android=/usr/local/lib/android/sdk/ndk/29.0.13846066/toolchains/llvm/prebuilt/linux-x86_64/bin/clang CFLAGS_aarch64-linux-android=--target=aarch64-linux-android26 CXXFLAGS_aarch64-linux-android=--target=aarch64-linux-android26 CXX_aarch64-linux-android=/usr/local/lib/android/sdk/ndk/29.0.13846066/toolchains/llvm/prebuilt/linux-x86_64/bin/clang++ cargo build --target aarch64-linux-android --release` had a non-zero exit code.
```
