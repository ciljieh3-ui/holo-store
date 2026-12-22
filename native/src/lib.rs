//! HoloStore native Android app: Rust + egui (no WebView, no HTML/JS).

pub mod api;
pub mod audio;
pub mod platform;
mod app;

pub use app::App;

use std::path::PathBuf;

pub fn desktop_data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        return std::env::temp_dir();
    }
    #[cfg(not(target_os = "android"))]
    {
        let base = std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|_| std::env::temp_dir());
        base.join("holostore-native")
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use std::sync::OnceLock;
    static LOG_ONCE: OnceLock<()> = OnceLock::new();
    LOG_ONCE.get_or_init(|| {
        android_logger::init_once(
            android_logger::Config::default().with_max_level(log::LevelFilter::Info),
        );
    });

    platform::init_android(app.vm_as_ptr() as usize, app.activity_as_ptr() as usize);

    let dir = app
        .internal_data_path()
        .unwrap_or_else(std::env::temp_dir);
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    eframe::run_native(
        "HoloStore",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, dir.clone())))),
    )
    .unwrap();
}
