# CI failure log

```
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
  [1m[94m--> [0msrc/app/widgets.rs:64:47
   [1m[94m|[0m
[1m[94m64[0m [1m[94m|[0m     style.visuals.window_stroke = Stroke::new(1.0, BORDER2);
   [1m[94m|[0m                                               [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:66:66
   [1m[94m|[0m
[1m[94m66[0m [1m[94m|[0m     style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
   [1m[94m|[0m                                                                  [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:67:66
   [1m[94m|[0m
[1m[94m67[0m [1m[94m|[0m     style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
   [1m[94m|[0m                                                                  [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:71:60
   [1m[94m|[0m
[1m[94m71[0m [1m[94m|[0m     style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER2);
   [1m[94m|[0m                                                            [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:72:60
   [1m[94m|[0m
[1m[94m72[0m [1m[94m|[0m     style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
   [1m[94m|[0m                                                            [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:76:59
   [1m[94m|[0m
[1m[94m76[0m [1m[94m|[0m     style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER2);
   [1m[94m|[0m                                                           [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:77:59
   [1m[94m|[0m
[1m[94m77[0m [1m[94m|[0m     style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
   [1m[94m|[0m                                                           [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:81:58
   [1m[94m|[0m
[1m[94m81[0m [1m[94m|[0m     style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
   [1m[94m|[0m                                                          [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:84:50
   [1m[94m|[0m
[1m[94m84[0m [1m[94m|[0m     style.visuals.selection.stroke = Stroke::new(1.0, TEXT);
   [1m[94m|[0m                                                  [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
  [1m[94m--> [0msrc/app/widgets.rs:85:52
   [1m[94m|[0m
[1m[94m85[0m [1m[94m|[0m     style.visuals.text_cursor.stroke = Stroke::new(2.0, TEXT);
   [1m[94m|[0m                                                    [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `2.0_f32`[0m
   [1m[94m|[0m
   [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:460:58
    [1m[94m|[0m
[1m[94m460[0m [1m[94m|[0m         p.circle_stroke(c, size / 2.0 - 0.5, Stroke::new(1.0, BORDER2));
    [1m[94m|[0m                                                          [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:503:45
    [1m[94m|[0m
[1m[94m503[0m [1m[94m|[0m         p.rect_stroke(rect, cr, Stroke::new(1.0, BORDER2), egui::StrokeKind::Inside);
    [1m[94m|[0m                                             [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:559:53
    [1m[94m|[0m
[1m[94m559[0m [1m[94m|[0m         (Color32::TRANSPARENT, ACCENT3, Stroke::new(1.0, BORDER2))
    [1m[94m|[0m                                                     [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:573:83
    [1m[94m|[0m
[1m[94m573[0m [1m[94m|[0m         (Color32::from_rgba_unmultiplied(165, 165, 165, 31), ACCENT3, Stroke::new(1.0, BORDER2))
    [1m[94m|[0m                                                                                   [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:575:51
    [1m[94m|[0m
[1m[94m575[0m [1m[94m|[0m         (Color32::TRANSPARENT, TEXT2, Stroke::new(1.0, BORDER2))
    [1m[94m|[0m                                                   [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:608:29
    [1m[94m|[0m
[1m[94m608[0m [1m[94m|[0m         .stroke(Stroke::new(1.0, BORDER))
    [1m[94m|[0m                             [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:636:29
    [1m[94m|[0m
[1m[94m636[0m [1m[94m|[0m         .stroke(Stroke::new(1.0, BORDER))
    [1m[94m|[0m                             [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[33mwarning[0m[1m: falling back to `f32` as the trait bound `f32: From<f64>` is not satisfied[0m
   [1m[94m--> [0msrc/app/widgets.rs:812:33
    [1m[94m|[0m
[1m[94m812[0m [1m[94m|[0m             .stroke(Stroke::new(1.0, BORDER2))
    [1m[94m|[0m                                 [1m[33m^^^[0m [1m[33mhelp: explicitly specify the type as `f32`: `1.0_f32`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mwarning[0m: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
    [1m[94m= [0m[1mnote[0m: for more information, see issue #154024 <https://github.com/rust-lang/rust/issues/154024>

[1m[91merror[E0308][0m[1m: mismatched types[0m
   [1m[94m--> [0msrc/app/widgets.rs:821:5
    [1m[94m|[0m
[1m[94m821[0m [1m[94m|[0m [1m[91m/[0m     ui.add(
[1m[94m822[0m [1m[94m|[0m [1m[91m|[0m         egui::Image::new((tex.id(), size * scale))
[1m[94m823[0m [1m[94m|[0m [1m[91m|[0m             .corner_radius(10),
[1m[94m824[0m [1m[94m|[0m [1m[91m|[0m     )
    [1m[94m|[0m [1m[91m|_____^[0m [1m[91mexpected `()`, found `Response`[0m
    [1m[94m|[0m
[1m[96mhelp[0m: consider using a semicolon here
    [1m[94m|[0m
[1m[94m824[0m [1m[94m| [0m    )[92m;[0m
    [1m[94m|[0m      [92m+[0m
[1m[96mhelp[0m: try adding a return type
    [1m[94m|[0m
[1m[94m818[0m [1m[94m| [0mpub(crate) fn preview_image(ui: &mut egui::Ui, tex: &egui::TextureHandle, max_w: f32, max_h: f32)[92m -> eframe::egui::Response[0m {
    [1m[94m|[0m                                                                                                   [92m+++++++++++++++++++++++++[0m

[1mSome errors have detailed explanations: E0308, E0599.[0m
[1mFor more information about an error, try `rustc --explain E0308`.[0m
[1m[33mwarning[0m: `holostore-native` (lib) generated 77 warnings
[1m[91merror[0m: could not compile `holostore-native` (lib) due to 2 previous errors; 77 warnings emitted
Error: Command `AR_aarch64-linux-android=/usr/local/lib/android/sdk/ndk/29.0.13846066/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-ar CARGO_ENCODED_RUSTFLAGS=-Clink-arg=--target=aarch64-linux-android26\u{1f}-L\u{1f}/home/runner/work/holo-store/holo-store/native/target/cargo-apk-temp-extra-link-libraries CARGO_TARGET_AARCH64_LINUX_ANDROID_AR=/usr/local/lib/android/sdk/ndk/29.0.13846066/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-ar CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=/usr/local/lib/android/sdk/ndk/29.0.13846066/toolchains/llvm/prebuilt/linux-x86_64/bin/clang CC_aarch64-linux-android=/usr/local/lib/android/sdk/ndk/29.0.13846066/toolchains/llvm/prebuilt/linux-x86_64/bin/clang CFLAGS_aarch64-linux-android=--target=aarch64-linux-android26 CXXFLAGS_aarch64-linux-android=--target=aarch64-linux-android26 CXX_aarch64-linux-android=/usr/local/lib/android/sdk/ndk/29.0.13846066/toolchains/llvm/prebuilt/linux-x86_64/bin/clang++ cargo build --target aarch64-linux-android --release` had a non-zero exit code.
```
