//! The `--screenshot` of the program: what was on the window, saved as a PNG.

use luminifex_domain::presenter::Screenshot;

use super::Shell;

impl Shell {
    pub(super) fn save_screenshot(&mut self, shot: &Screenshot) {
        self.exit_requested = true;
        let Some(path) = self.core.cli().screenshot.clone() else {
            return;
        };
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            let _ = std::fs::create_dir_all(dir);
        }
        let result = std::fs::File::create(&path)
            .map_err(|e| e.to_string())
            .and_then(|file| {
                let mut encoder =
                    png::Encoder::new(std::io::BufWriter::new(file), shot.width, shot.height);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                encoder
                    .write_header()
                    .and_then(|mut w| w.write_image_data(&shot.rgba))
                    .map_err(|e| e.to_string())
            });
        match result {
            Ok(()) => println!("saved {}", path.display()),
            Err(e) => luminifex_domain::log_error!("could not save {}: {e}", path.display()),
        }
    }
}
