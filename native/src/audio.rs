//! Audio playback for the Music page (Android uses rodio + AAudio / cpal).
//! Desktop builds only keep the same API as a stub so `cargo check` works.

#[cfg(target_os = "android")]
pub struct MusicEngine {
    _stream: rodio::OutputStream,
    sink: rodio::Sink,
}

#[cfg(target_os = "android")]
impl MusicEngine {
    /// Opens the device speaker once and plays the given audio file.
    pub fn load_and_play(path: &str) -> Result<Self, String> {
        let stream = rodio::OutputStreamBuilder::open_default_stream()
            .map_err(|e| format!("Audio output gagal: {e}"))?;
        let file = std::fs::File::open(path).map_err(|e| format!("File audio: {e}"))?;
        let decoder = rodio::Decoder::new(std::io::BufReader::new(file))
            .map_err(|e| format!("Format audio tidak didukung: {e}"))?;
        let sink = rodio::Sink::connect_new(stream.mixer());
        sink.set_volume(1.0);
        sink.append(decoder);
        sink.play();
        Ok(Self {
            _stream: stream,
            sink,
        })
    }

    pub fn pause(&self) {
        self.sink.pause();
    }

    pub fn resume(&self) {
        self.sink.play();
    }

    pub fn is_paused(&self) -> bool {
        self.sink.is_paused()
    }

    pub fn seek(&self, secs: f64) {
        let secs = if secs.is_finite() && secs > 0.0 { secs } else { 0.0 };
        let _ = self.sink.try_seek(std::time::Duration::from_secs_f64(secs));
    }

    pub fn position(&self) -> f64 {
        self.sink.get_pos().as_secs_f64()
    }

    pub fn finished(&self) -> bool {
        self.sink.empty()
    }

    pub fn stop(&self) {
        self.sink.stop();
    }
}

#[cfg(not(target_os = "android"))]
pub struct MusicEngine;

#[cfg(not(target_os = "android"))]
impl MusicEngine {
    pub fn load_and_play(_path: &str) -> Result<Self, String> {
        Err("Pemutar musik hanya tersedia di Android.".into())
    }
    pub fn pause(&self) {}
    pub fn resume(&self) {}
    pub fn is_paused(&self) -> bool {
        true
    }
    pub fn seek(&self, _secs: f64) {}
    pub fn position(&self) -> f64 {
        0.0
    }
    pub fn finished(&self) -> bool {
        false
    }
    pub fn stop(&self) {}
}
