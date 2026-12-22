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
ity `pub(crate)`[0m
   [1m[94m|[0m
[1m[92mnote[0m: but type `app::Msg` is only usable at visibility `pub(self)`
  [1m[94m--> [0msrc/app/mod.rs:87:1
   [1m[94m|[0m
[1m[94m87[0m [1m[94m|[0m enum Msg {
   [1m[94m|[0m [1m[92m^^^^^^^^[0m
   [1m[94m= [0m[1mnote[0m: `#[warn(private_bounds)]` on by default

[1m[33mwarning[0m[1m: type `app::Page` is more private than the item `logic::<impl app::App>::go`[0m
   [1m[94m--> [0msrc/app/logic.rs:147:5
    [1m[94m|[0m
[1m[94m147[0m [1m[94m|[0m     pub(crate) fn go(&mut self, page: Page) {
    [1m[94m|[0m     [1m[33m^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^[0m [1m[33mmethod `logic::<impl app::App>::go` is reachable at visibility `pub(crate)`[0m
    [1m[94m|[0m
[1m[92mnote[0m: but type `app::Page` is only usable at visibility `pub(self)`
   [1m[94m--> [0msrc/app/mod.rs:37:1
    [1m[94m|[0m
[1m[94m 37[0m [1m[94m|[0m enum Page {
    [1m[94m|[0m [1m[92m^^^^^^^^^[0m
    [1m[94m= [0m[1mnote[0m: `#[warn(private_interfaces)]` on by default

[1m[33mwarning[0m[1m: type `app::AuthMode` is more private than the item `logic::<impl app::App>::open_auth`[0m
   [1m[94m--> [0msrc/app/logic.rs:171:5
    [1m[94m|[0m
[1m[94m171[0m [1m[94m|[0m     pub(crate) fn open_auth(&mut self, mode: AuthMode) {
    [1m[94m|[0m     [1m[33m^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^[0m [1m[33mmethod `logic::<impl app::App>::open_auth` is reachable at visibility `pub(crate)`[0m
    [1m[94m|[0m
[1m[92mnote[0m: but type `app::AuthMode` is only usable at visibility `pub(self)`
   [1m[94m--> [0msrc/app/mod.rs:56:1
    [1m[94m|[0m
[1m[94m 56[0m [1m[94m|[0m enum AuthMode {
    [1m[94m|[0m [1m[92m^^^^^^^^^^^^^[0m

[1m[33mwarning[0m[1m: type `app::CartItem` is more private than the item `logic::<impl app::App>::subtotal`[0m
   [1m[94m--> [0msrc/app/logic.rs:214:5
    [1m[94m|[0m
[1m[94m214[0m [1m[94m|[0m     pub(crate) fn subtotal(&self, items: &[CartItem]) -> i64 {
    [1m[94m|[0m     [1m[33m^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^[0m [1m[33mmethod `logic::<impl app::App>::subtotal` is reachable at visibility `pub(crate)`[0m
    [1m[94m|[0m
[1m[92mnote[0m: but type `app::CartItem` is only usable at visibility `pub(self)`
   [1m[94m--> [0msrc/app/mod.rs:62:1
    [1m[94m|[0m
[1m[94m 62[0m [1m[94m|[0m struct CartItem {
    [1m[94m|[0m [1m[92m^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m[1m: type `app::CartItem` is more private than the item `logic::<impl app::App>::discount`[0m
   [1m[94m--> [0msrc/app/logic.rs:221:5
    [1m[94m|[0m
[1m[94m221[0m [1m[94m|[0m     pub(crate) fn discount(&self, items: &[CartItem]) -> i64 {
    [1m[94m|[0m     [1m[33m^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^[0m [1m[33mmethod `logic::<impl app::App>::discount` is reachable at visibility `pub(crate)`[0m
    [1m[94m|[0m
[1m[92mnote[0m: but type `app::CartItem` is only usable at visibility `pub(self)`
   [1m[94m--> [0msrc/app/mod.rs:62:1
    [1m[94m|[0m
[1m[94m 62[0m [1m[94m|[0m struct CartItem {
    [1m[94m|[0m [1m[92m^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m[1m: type `app::CartItem` is more private than the item `logic::<impl app::App>::items_text`[0m
   [1m[94m--> [0msrc/app/logic.rs:243:5
    [1m[94m|[0m
[1m[94m243[0m [1m[94m|[0m     pub(crate) fn items_text(&self, items: &[CartItem]) -> String {
    [1m[94m|[0m     [1m[33m^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^[0m [1m[33mmethod `logic::<impl app::App>::items_text` is reachable at visibility `pub(crate)`[0m
    [1m[94m|[0m
[1m[92mnote[0m: but type `app::CartItem` is only usable at visibility `pub(self)`
   [1m[94m--> [0msrc/app/mod.rs:62:1
    [1m[94m|[0m
[1m[94m 62[0m [1m[94m|[0m struct CartItem {
    [1m[94m|[0m [1m[92m^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m[1m: type `app::CartItem` is more private than the item `logic::<impl app::App>::start_checkout`[0m
   [1m[94m--> [0msrc/app/logic.rs:254:5
    [1m[94m|[0m
[1m[94m254[0m [1m[94m|[0m     pub(crate) fn start_checkout(&mut self, items: Vec<CartItem>) {
    [1m[94m|[0m     [1m[33m^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^[0m [1m[33mmethod `logic::<impl app::App>::start_checkout` is reachable at visibility `pub(crate)`[0m
    [1m[94m|[0m
[1m[92mnote[0m: but type `app::CartItem` is only usable at visibility `pub(self)`
   [1m[94m--> [0msrc/app/mod.rs:62:1
    [1m[94m|[0m
[1m[94m 62[0m [1m[94m|[0m struct CartItem {
    [1m[94m|[0m [1m[92m^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m: `holostore-native` (lib) generated 50 warnings (run `cargo fix --lib -p holostore-native` to apply 42 suggestions)
[1m[92m    Finished[0m `release` profile [optimized] target(s) in 44.22s
Error: Configure a release keystore via `[package.metadata.android.signing.release]`
```
