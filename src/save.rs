//! Progress in `GIZLET_SAVE_DIR/progress.txt`: plain lines `stars <night> <n>`,
//! `plays <night> <n>` and `lang <zh|en>`. Unknown lines are skipped, so older
//! and newer saves still load. In a browser gizlet-input keeps the file
//! (web/saves.js).

use crate::nights::NIGHTS;
use std::path::PathBuf;

const FILE: &str = "progress.txt";

#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn lo_restore_save();
    fn lo_flush_save() -> i32;
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Save {
    dir: PathBuf,
    /// Best stars per night.
    pub stars: [u8; NIGHTS as usize],
    /// Nights started, which seed their variation.
    pub plays: [u32; NIGHTS as usize],
    /// `zh` or `en` once the player has chosen.
    pub lang: String,
    pub failed: bool,
}

impl Save {
    pub fn load() -> Save {
        #[cfg(target_os = "emscripten")]
        unsafe {
            lo_restore_save()
        };
        let dir = std::env::var_os("GIZLET_SAVE_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                if cfg!(target_os = "macos") {
                    std::env::var_os("HOME")
                        .map(|home| PathBuf::from(home).join("Library/Application Support/io.gizlet.lights-on"))
                } else if cfg!(windows) {
                    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("LightsOn/saves"))
                } else {
                    None
                }
            })
            .unwrap_or_else(|| PathBuf::from("save"));
        let mut s = Save { dir, ..Save::default() };
        if let Ok(text) = std::fs::read_to_string(s.dir.join(FILE)) {
            s.parse(&text);
        }
        s
    }

    fn parse(&mut self, text: &str) {
        for line in text.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            match words.as_slice() {
                ["stars", n, v] => {
                    if let (Ok(n), Ok(v)) = (n.parse::<usize>(), v.parse::<u8>()) {
                        if (1..=NIGHTS as usize).contains(&n) {
                            self.stars[n - 1] = v.min(3);
                        }
                    }
                }
                ["plays", n, v] => {
                    if let (Ok(n), Ok(v)) = (n.parse::<usize>(), v.parse::<u32>()) {
                        if (1..=NIGHTS as usize).contains(&n) {
                            self.plays[n - 1] = v;
                        }
                    }
                }
                ["lang", l] if *l == "zh" || *l == "en" => self.lang = l.to_string(),
                _ => {}
            }
        }
    }

    fn text(&self) -> String {
        let mut out = String::new();
        if !self.lang.is_empty() {
            out.push_str(&format!("lang {}\n", self.lang));
        }
        for n in 0..NIGHTS as usize {
            out.push_str(&format!("stars {} {}\nplays {} {}\n", n + 1, self.stars[n], n + 1, self.plays[n]));
        }
        out
    }

    pub fn store(&mut self) {
        let ok = std::fs::create_dir_all(&self.dir).and_then(|_| {
            let tmp = self.dir.join("progress.tmp");
            std::fs::write(&tmp, self.text())?;
            std::fs::rename(&tmp, self.dir.join(FILE))
        });
        self.failed = ok.is_err();
        #[cfg(target_os = "emscripten")]
        {
            self.failed = self.failed || unsafe { lo_flush_save() } == 0;
        }
    }

    /// Night `n` (1-based) is open: the first, or one after a cleared night.
    pub fn unlocked(&self, n: u8) -> bool {
        n == 1 || self.stars[n as usize - 2] > 0 || std::env::var("LIGHTS_ON_UNLOCK").is_ok_and(|v| v == "1")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_skips_unknown_lines() {
        let mut s = Save::default();
        s.parse("lang en\nstars 1 3\nstars 2 1\nplays 1 7\nfuture thing 9\nstars 9 3\n");
        assert_eq!((s.lang.as_str(), s.stars, s.plays), ("en", [3, 1, 0], [7, 0, 0]));
        let mut again = Save::default();
        again.parse(&s.text());
        assert_eq!((again.stars, again.plays, again.lang), (s.stars, s.plays, s.lang.clone()));
        assert!(s.unlocked(1) && s.unlocked(2) && s.unlocked(3));
        assert!(!Save::default().unlocked(2));
    }
}
