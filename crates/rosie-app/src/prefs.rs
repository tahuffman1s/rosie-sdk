//! Rosie's saved settings: one `key = value` per line in `<data>/settings.txt`, written
//! atomically on every change. Each feature uses its own key prefix (`reader.`, `ui.`,
//! `quick.`, `airplane`, `time.`, `calibre.`, `apps.`), so modules never share a struct.
//!
//! Rosie writes the file; an app reads it ([`crate::Ctx::settings`]) to do as the user
//! chose there: how the panel is refreshed ([`refresh_policy`], which the app loop applies
//! by itself) and the size of the interface's text ([`text_scale`]). An app keeps its own
//! settings in its own data folder, where [`Prefs::load`] reads and writes a file of the
//! same form.
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use rosie_ui::refresh::{Bias, Foresee, Policy};
use rosie_ui::rotate::{Mode, Rotation};

pub const FILE: &str = "settings.txt";

#[derive(Debug, Default)]
pub struct Prefs {
    path: Option<PathBuf>,
    map: BTreeMap<String, String>,
}

impl Prefs {
    /// Loads `<dir>/settings.txt` (missing or unreadable: empty, still saved there).
    pub fn load(dir: &Path) -> Prefs {
        let path = dir.join(FILE);
        let map = std::fs::read_to_string(&path).map(|s| parse(&s)).unwrap_or_default();
        Prefs { path: Some(path), map }
    }

    /// Kept in memory only (tests).
    pub fn memory() -> Prefs {
        Prefs::default()
    }

    pub fn str(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(String::as_str)
    }

    pub fn get<T: FromStr>(&self, key: &str) -> Option<T> {
        self.str(key).and_then(|v| v.parse().ok())
    }

    pub fn get_or<T: FromStr>(&self, key: &str, default: T) -> T {
        self.get(key).unwrap_or(default)
    }

    pub fn bool(&self, key: &str, default: bool) -> bool {
        match self.str(key) {
            Some("1" | "true" | "on") => true,
            Some("0" | "false" | "off") => false,
            _ => default,
        }
    }

    /// Sets and saves. Values are one line (newlines become spaces).
    pub fn set(&mut self, key: &str, value: impl ToString) {
        let v = value.to_string().replace(['\n', '\r'], " ");
        if self.map.get(key) == Some(&v) {
            return;
        }
        self.map.insert(key.to_string(), v);
        if let Err(e) = self.save() {
            eprintln!("rosie: settings: {e}");
        }
    }

    pub fn remove(&mut self, key: &str) {
        if self.map.remove(key).is_some() {
            if let Err(e) = self.save() {
                eprintln!("rosie: settings: {e}");
            }
        }
    }

    /// Keys starting with `prefix`, with their values.
    pub fn with_prefix<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        self.map.range(prefix.to_string()..).take_while(move |(k, _)| k.starts_with(prefix)).map(|(k, v)| (k.as_str(), v.as_str()))
    }

    fn save(&self) -> io::Result<()> {
        let Some(path) = &self.path else { return Ok(()) };
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let mut s = String::new();
        for (k, v) in &self.map {
            s.push_str(k);
            s.push_str(" = ");
            s.push_str(v);
            s.push('\n');
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, s)?;
        std::fs::rename(&tmp, path)
    }
}

fn parse(s: &str) -> BTreeMap<String, String> {
    s.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

/// Settings keys of the panel (Settings, Screen).
pub const REFRESH_BIAS: &str = "ui.refresh.bias"; // speed | balanced | quality
pub const REFRESH_FAST: &str = "ui.refresh.fast"; // fast two-level mode
pub const REFRESH_DU: &str = "ui.refresh.du"; // black/white mode for black/white content
pub const REFRESH_GHOST: &str = "ui.refresh.ghost_full"; // full refresh when ghosting has built up
pub const REFRESH_DIRECT: &str = "ui.refresh.direct"; // the direct mode in place of the fast one, where the panel has it
pub const REFRESH_GREYS: &str = "ui.refresh.quick_greys"; // grey updates in the panel's own shorter mode
/// Greys as dots where a screen is shown in a quick mode (`rosie_ui::refresh::dots`).
pub const REFRESH_DOTS: &str = "ui.refresh.dots";
/// The clean-up of a fast area by the shadows foreseen and not by count
/// (`rosie_ui::refresh::Planner::set_foresee`): off unless switched on.
pub const REFRESH_FORESEE: &str = "ui.refresh.foresee";
/// With it, the bound from which a clean-up is a flash (`Foresee::flash`), for trying
/// values on a panel; not set, the planner's own.
pub const REFRESH_FORESEE_FLASH: &str = "ui.refresh.foresee_flash";
/// The size of the interface's text: `small`, `normal` or `large`.
pub const TEXT_SIZE: &str = "ui.text_size";

/// How the user wants the panel refreshed.
pub fn refresh_policy(prefs: &Prefs) -> Policy {
    let bias = match prefs.str(REFRESH_BIAS) {
        Some("speed") => Bias::Speed,
        Some("quality") => Bias::Quality,
        _ => Bias::Balanced,
    };
    Policy {
        bias,
        fast: prefs.bool(REFRESH_FAST, true),
        du: prefs.bool(REFRESH_DU, true),
        flash_promote: prefs.bool(REFRESH_GHOST, true),
        direct: prefs.bool(REFRESH_DIRECT, true),
    }
}

/// Grey updates in the panel's own shorter mode (`Display::quick_greys`). Off unless chosen:
/// it has been seen to leave faint shadows.
pub fn quick_greys(prefs: &Prefs) -> bool {
    prefs.bool(REFRESH_GREYS, false)
}

/// Pictures as dots while a screen is shown in a quick mode: on unless switched off.
pub fn dots(prefs: &Prefs) -> bool {
    prefs.bool(REFRESH_DOTS, true)
}

/// Clean-ups by the shadows foreseen, if the user switched that on.
pub fn foresee(prefs: &Prefs) -> Option<Foresee> {
    let own = Foresee::default();
    prefs.bool(REFRESH_FORESEE, false).then(|| Foresee { flash: prefs.get_or(REFRESH_FORESEE_FLASH, own.flash), ..own })
}

/// What the user's text size multiplies every size by (`Text::set_scale`).
pub fn text_scale(prefs: &Prefs) -> f32 {
    match prefs.str(TEXT_SIZE) {
        Some("small") => 0.9,
        Some("large") => 1.15,
        _ => 1.0,
    }
}

/// The orientation the user chose: `auto`, `portrait`, `landscape`, `portrait-inverted`,
/// `landscape-inverted`.
pub const ORIENTATION: &str = "display.orientation";
/// Rosie 0.2.x, read only where [`ORIENTATION`] is not set. `display.rotation` is also where
/// the rotation last applied is kept (0 / 90 / 180 / 270).
pub const OLD_AUTO_ROTATE: &str = "display.auto_rotate";
pub const OLD_ROTATION: &str = "display.rotation";

/// The saved orientation; without [`ORIENTATION`], the 0.2.x settings; default fixed
/// portrait.
pub fn orientation(prefs: &Prefs) -> Mode {
    if let Some(m) = prefs.str(ORIENTATION).and_then(Mode::parse) {
        return m;
    }
    if prefs.bool(OLD_AUTO_ROTATE, false) {
        return Mode::Auto;
    }
    match prefs.get_or(OLD_ROTATION, 0u32) {
        180 => Mode::Fixed(Rotation::R180),
        _ => Mode::Fixed(Rotation::R0),
    }
}

/// The rotation Rosie's interface starts in: the fixed one, or for `auto` the last one
/// applied. Reads only.
pub fn rotation(prefs: &Prefs) -> Rotation {
    match orientation(prefs) {
        Mode::Fixed(r) => r,
        Mode::Auto => Rotation::from_quarter_turns((prefs.get_or(OLD_ROTATION, 0u32) / 90 % 4) as u8),
    }
}

/// Rosie's own settings, for reading: `<data>/settings.txt` (the simulator's are in
/// `<data>/sim`). Missing: empty, and every question gets its default.
pub fn of_rosie(paths: &rosie_platform::Paths, sim: bool) -> Prefs {
    if sim {
        Prefs::load(&paths.data.join("sim"))
    } else {
        Prefs::load(&paths.data)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = Prefs::load(dir.path());
        p.set("reader.font", "Literata");
        p.set("reader.size", 11.5);
        p.set("airplane", true);
        let p = Prefs::load(dir.path());
        assert_eq!(p.str("reader.font"), Some("Literata"));
        assert_eq!(p.get::<f32>("reader.size"), Some(11.5));
        assert!(p.bool("airplane", false));
        assert_eq!(p.with_prefix("reader.").count(), 2);
        assert_eq!(p.get_or("missing", 3), 3);
    }

    #[test]
    fn the_users_choices_for_the_panel_and_the_text() {
        let mut p = Prefs::memory();
        assert_eq!(refresh_policy(&p), Policy::default());
        assert!(!quick_greys(&p));
        assert_eq!(text_scale(&p), 1.0);
        p.set(REFRESH_BIAS, "quality");
        p.set(REFRESH_FAST, "off");
        p.set(REFRESH_DIRECT, "off");
        p.set(TEXT_SIZE, "large");
        let pol = refresh_policy(&p);
        assert_eq!((pol.bias, pol.fast, pol.du, pol.direct), (Bias::Quality, false, true, false));
        assert_eq!(text_scale(&p), 1.15);
        // Shadows foreseen: off until switched on, then with the planner's bound or the user's.
        assert_eq!(foresee(&p), None);
        p.set(REFRESH_FORESEE, "on");
        assert_eq!(foresee(&p), Some(Foresee::default()));
        p.set(REFRESH_FORESEE_FLASH, 900);
        assert_eq!(foresee(&p).unwrap().flash, 900);
    }
}
