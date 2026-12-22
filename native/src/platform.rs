//! Platform glue: open links in the system browser and pick an image with the
//! Android system picker (through MainActivity.java).

use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickOutcome {
    Picked { path: String, name: String },
    Cancelled,
    Error(String),
}

static PICKED: Mutex<Option<PickOutcome>> = Mutex::new(None);

#[cfg(target_os = "android")]
static VM_PTR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(target_os = "android")]
static ACTIVITY_PTR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(target_os = "android")]
pub fn init_android(vm: usize, activity: usize) {
    VM_PTR.store(vm, std::sync::atomic::Ordering::SeqCst);
    ACTIVITY_PTR.store(activity, std::sync::atomic::Ordering::SeqCst);
}

/// Opens an http(s) link in the phone browser / YouTube app. On desktop the
/// default system opener is used.
pub fn open_url(url: &str) {
    let url = url.trim();
    if url.is_empty() {
        return;
    }
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return;
    }
    #[cfg(target_os = "android")]
    {
        let _ = android_call("openExternal", Some(url));
    }
    #[cfg(all(not(target_os = "android"), target_os = "macos"))]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(not(target_os = "android"), target_os = "windows"))]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
    #[cfg(all(not(target_os = "android"), not(target_os = "macos"), not(target_os = "windows")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

/// Starts the Android system document picker for images. The result arrives
/// later through `take_picked()`.
pub fn pick_image() {
    #[cfg(target_os = "android")]
    {
        if let Err(e) = android_call("startImagePicker", None) {
            *PICKED.lock().unwrap() = Some(PickOutcome::Error(e));
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        *PICKED.lock().unwrap() = Some(PickOutcome::Error(
            "Pemilih gambar hanya tersedia di Android.".into(),
        ));
    }
}

pub fn take_picked() -> Option<PickOutcome> {
    PICKED.lock().unwrap().take()
}

#[cfg(target_os = "android")]
fn android_call(method: &str, arg: Option<&str>) -> Result<(), String> {
    use jni::objects::{JObject, JValue};
    use std::sync::atomic::Ordering;

    let vm = VM_PTR.load(Ordering::SeqCst);
    let act = ACTIVITY_PTR.load(Ordering::SeqCst);
    if vm == 0 || act == 0 {
        return Err("Jembatan Android belum siap.".into());
    }
    let jvm = unsafe { jni::JavaVM::from_raw(vm as *mut jni::sys::JavaVM) }
        .map_err(|e| format!("JVM: {e}"))?;
    let mut env = jvm
        .attach_current_thread()
        .map_err(|e| format!("JNI: {e}"))?;
    let activity = unsafe { JObject::from_raw(act as jni::sys::jobject) };
    match arg {
        Some(s) => {
            let js = env
                .new_string(s)
                .map_err(|e| format!("JNI string: {e}"))?;
            env.call_method(
                &activity,
                method,
                "(Ljava/lang/String;)V",
                &[JValue::Object(&js)],
            )
            .map_err(|e| format!("JNI call: {e}"))?;
        }
        None => {
            env.call_method(&activity, method, "()V", &[])
                .map_err(|e| format!("JNI call: {e}"))?;
        }
    }
    Ok(())
}

/// Called from MainActivity.java after the picker closes.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_id_ciljieh_holostore_MainActivity_onPickerResult<'local>(
    mut env: jni::JNIEnv<'local>,
    _this: jni::objects::JObject<'local>,
    path: jni::objects::JString<'local>,
    name: jni::objects::JString<'local>,
    error: jni::objects::JString<'local>,
) {
    let err: String = env
        .get_string(&error)
        .map(|s| s.into())
        .unwrap_or_default();
    let outcome = if !err.is_empty() {
        if err == "cancelled" {
            PickOutcome::Cancelled
        } else {
            PickOutcome::Error(err)
        }
    } else {
        let p: String = env
            .get_string(&path)
            .map(|s| s.into())
            .unwrap_or_default();
        let n: String = env
            .get_string(&name)
            .map(|s| s.into())
            .unwrap_or_default();
        if p.is_empty() {
            PickOutcome::Cancelled
        } else {
            PickOutcome::Picked {
                path: p,
                name: if n.is_empty() { "gambar.jpg".into() } else { n },
            }
        }
    };
    *PICKED.lock().unwrap() = Some(outcome);
}
