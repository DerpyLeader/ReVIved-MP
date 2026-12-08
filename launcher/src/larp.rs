//! larp (the CNF build, github.com/larpcity/larp): finding its folder and checking it.
//!
//! A FULL release zip is a ready-to-run `Larp\` folder: `configure.cmd` (writes `game-dir.txt`), `series-s.cmd`,
//! `series-x.cmd` (they run `bin\launch.ps1`, which clears inherited `LARP_*` settings and starts `bin\larp.exe`),
//! and `mods\`, whose `.dll`/`.asi` files larp loads itself.

use std::path::{Path, PathBuf};

/// Which console larp pretends to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub enum Console {
    #[default]
    SeriesS,
    SeriesX,
}

impl Console {
    /// The larp launcher for it.
    pub fn script(self) -> &'static str {
        match self {
            Console::SeriesS => "series-s.cmd",
            Console::SeriesX => "series-x.cmd",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Console::SeriesS => "Xbox Series S",
            Console::SeriesX => "Xbox Series X",
        }
    }
    /// larp's own advice (its README): Series S for 8-12 GB cards, Series X for 16 GB and up.
    pub fn hint(self) -> &'static str {
        match self {
            Console::SeriesS => "Lighter. larp recommends it for 8 to 12 GB graphics cards. ReVIved is tested on it.",
            Console::SeriesX => "Sharper, heavier. larp recommends it for 16 GB cards and up.",
        }
    }
}

/// What a folder holds, as far as larp goes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LarpCheck {
    pub root: PathBuf,
    /// `bin\larp.exe` is there.
    pub has_exe: bool,
    /// `series-s.cmd` / `series-x.cmd` are there.
    pub has_series_s: bool,
    pub has_series_x: bool,
    /// The game folder from `game-dir.txt`, when it is set.
    pub game_dir: Option<PathBuf>,
    /// `game_scarlett_master.exe` is in that game folder.
    pub game_ok: bool,
    /// `bin\larp.exe`'s size and modified time (seconds since 1970), to tell builds apart.
    pub exe_size: u64,
    pub exe_modified: Option<u64>,
}

impl LarpCheck {
    /// A folder larp can start from (the game folder is checked separately).
    pub fn is_larp(&self) -> bool {
        self.has_exe && (self.has_series_s || self.has_series_x)
    }
}

pub const GAME_EXE: &str = "game_scarlett_master.exe";

/// Checks a folder.
pub fn check(root: &Path) -> LarpCheck {
    let exe = root.join("bin").join("larp.exe");
    let meta = std::fs::metadata(&exe).ok();
    let game_dir = read_game_dir(root);
    let game_ok = game_dir.as_ref().is_some_and(|d| d.join(GAME_EXE).is_file());
    LarpCheck {
        root: root.to_path_buf(),
        has_exe: meta.as_ref().is_some_and(|m| m.is_file()),
        has_series_s: root.join(Console::SeriesS.script()).is_file(),
        has_series_x: root.join(Console::SeriesX.script()).is_file(),
        game_dir,
        game_ok,
        exe_size: meta.as_ref().map_or(0, |m| m.len()),
        exe_modified: meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs()),
    }
}

/// The game folder `configure.cmd` saved in `game-dir.txt` (UTF-8, maybe with a BOM, quotes or a trailing `\`).
pub fn read_game_dir(root: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(root.join("game-dir.txt")).ok()?;
    parse_game_dir(&text)
}

pub fn parse_game_dir(text: &str) -> Option<PathBuf> {
    let line = text.trim_start_matches('\u{feff}').lines().next()?.trim().trim_matches('"').trim();
    let line = line.trim_end_matches(['\\', '/']);
    (!line.is_empty()).then(|| PathBuf::from(line))
}

/// Saves the game folder the way larp's `configure.cmd` does: UTF-8 without a BOM, one line, CRLF.
pub fn write_game_dir(root: &Path, game_dir: &Path) -> std::io::Result<()> {
    let s = game_dir.to_string_lossy();
    let s = s.trim_end_matches(['\\', '/']);
    std::fs::write(root.join("game-dir.txt"), format!("{s}\r\n"))
}

/// A picked game folder, or the exe in it, as the folder.
pub fn game_folder_of(picked: &Path) -> PathBuf {
    if picked.file_name().is_some_and(|n| n.eq_ignore_ascii_case(GAME_EXE)) {
        picked.parent().map(Path::to_path_buf).unwrap_or_default()
    } else {
        picked.to_path_buf()
    }
}

/// Where larp usually is, most likely first: the tester's runner layout, the "CNF-Larp" install folder some
/// launchers use, and an unpacked FULL zip in Downloads or at the drive root.
pub fn candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(home) = crate::home_dir() {
        v.push(home.join("Downloads").join("revived").join("Larp"));
        v.push(home.join("Downloads").join("Larp"));
        v.push(home.join("Desktop").join("Larp"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        v.push(PathBuf::from(local).join("CNF-Larp"));
    }
    v.push(PathBuf::from(r"C:\Larp"));
    v
}

/// The first candidate that is a larp folder.
pub fn find() -> Option<PathBuf> {
    candidates().into_iter().find(|p| check(p).is_larp())
}

/// A picked folder, or `bin\larp.exe` / a launcher in it, as the larp root.
pub fn root_of(picked: &Path) -> PathBuf {
    let name = picked.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase());
    match name.as_deref() {
        Some("larp.exe") => picked.parent().and_then(Path::parent).map(Path::to_path_buf).unwrap_or_default(),
        Some(n) if n.ends_with(".cmd") => picked.parent().map(Path::to_path_buf).unwrap_or_default(),
        Some("bin") if picked.join("larp.exe").is_file() => picked.parent().map(Path::to_path_buf).unwrap_or_default(),
        _ => picked.to_path_buf(),
    }
}

/// Whether `larp.exe` runs now (Windows: `tasklist`; elsewhere: never).
pub fn is_running() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(out) = std::process::Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq larp.exe", "/NH", "/FO", "CSV"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            return String::from_utf8_lossy(&out.stdout).to_ascii_lowercase().contains("\"larp.exe\"");
        }
        false
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_dir_text_forms() {
        assert_eq!(parse_game_dir("G:\\gta6\\GTA6\r\n"), Some(PathBuf::from("G:\\gta6\\GTA6")));
        assert_eq!(parse_game_dir("\u{feff}\"G:\\a b\\\"\r\n"), Some(PathBuf::from("G:\\a b")));
        assert_eq!(parse_game_dir("  \r\n"), None);
    }

    #[test]
    fn checks_a_larp_folder() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        assert!(!check(root).is_larp());
        std::fs::create_dir_all(root.join("bin")).unwrap();
        std::fs::write(root.join("bin/larp.exe"), b"MZ").unwrap();
        std::fs::write(root.join("series-s.cmd"), b"@echo off").unwrap();
        let game = root.join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join(GAME_EXE), b"MZ").unwrap();
        write_game_dir(root, &game).unwrap();
        let c = check(root);
        assert!(c.is_larp() && c.has_series_s && !c.has_series_x);
        assert_eq!(c.game_dir.as_deref(), Some(game.as_path()));
        assert!(c.game_ok);
        assert_eq!(c.exe_size, 2);
        assert_eq!(root_of(&root.join("bin/larp.exe")), root);
        assert_eq!(root_of(&root.join("series-s.cmd")), root);
        assert_eq!(game_folder_of(&game.join(GAME_EXE)), game);
    }
}
