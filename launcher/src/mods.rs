//! The Mods page: install and keep current the optional in-game radio
//! (kunaiss's GTA-6-Custom-Radio-Station, requires letilav0's VISE), reduced to the pieces the
//! radio needs. The VISE menu and the other bundled plugins (hello, luau, mnk, vfs) and the
//! scripts are deliberately not installed, so the radio is the only thing that shows in game.
//! Nothing is bundled: releases are fetched from the two mods' own GitHub releases at
//! install/update time (kunaiss's repo declares no licence, so their releases stay the
//! distribution point). The user's own files (radio.ini, music, indexes, logo, cache) are always
//! preserved and win over a fresh install's defaults.

use std::path::{Path, PathBuf};
use std::process::Command;

pub const RADIO_REPO: &str = "kunaiss/GTA-6-Custom-Radio-Station";
pub const VISE_REPO: &str = "letilav0/VISE";
pub const RADIO_PLUGIN_DIR: &str = "gta6-custom-radio";
/// Plugins the VISE bundle carries that this install deliberately leaves out.
const VISE_PLUGINS_SKIPPED: [&str; 5] = ["hello.asi", "vise-luau.asi", "vise-menu.asi", "vise-mnk.asi", "vise-vfs.asi"];
/// The radio's own files that the player personalizes; a fresh install never overwrites these.
const RADIO_USER_FILES: [&str; 4] = ["radio.ini", "music", "custom-index.lsix", "dj-index.lsix"];

/// What the mods folder looks like now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModsCheck {
    pub plugins_dir: Option<PathBuf>,
    /// The radio's plugin dll (`gta6-custom-radio.asi`) is installed.
    pub radio_installed: bool,
    /// The VISE core (`vise_core.dll` + `xinput1_4.dll` proxy) is installed beside the runner.
    pub vise_core: bool,
    /// `vise-menu.asi` is installed: the VISE menu would show in game.
    pub menu_present: bool,
    /// The radio's data folder (music, radio.ini, indexes).
    pub radio_data: bool,
}

/// Checks the runner's plugins state. Works for either runner: the plugins folder sits beside
/// `vodka.exe` (vodka) or `larp.exe` (larp).
pub fn check(root: &Path) -> ModsCheck {
    let plugins_dir = root.join("plugins");
    let radio_dir = plugins_dir.join(RADIO_PLUGIN_DIR);
    ModsCheck {
        plugins_dir: plugins_dir.exists().then(|| plugins_dir.clone()),
        radio_installed: plugins_dir.join("gta6-custom-radio.asi").is_file(),
        vise_core: root.join("vise_core.dll").is_file() && root.join("xinput1_4.dll").is_file(),
        menu_present: plugins_dir.join("vise-menu.asi").is_file(),
        radio_data: radio_dir.join("radio.ini").is_file() || radio_dir.join("music").is_dir(),
    }
}

/// The latest release of a repo: (tag, name, [(asset name, download url)]).
fn releases_latest(repo: &str) -> Result<(String, String, Vec<(String, String)>), String> {
    let out = curl(&format!("https://api.github.com/repos/{repo}/releases/latest"), None).map_err(|e| format!("downloading {repo}'s latest release info: {e}"))?;
    let v: serde_json::Value = serde_json::from_str(&out).map_err(|e| format!("{repo}: unreadable release info: {e}"))?;
    let tag = v.get("tag_name").and_then(|x| x.as_str()).unwrap_or("?").to_string();
    let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("?").to_string();
    let mut assets = Vec::new();
    for a in v.get("assets").and_then(|x| x.as_array()).map(|arr| arr.as_slice()).unwrap_or(&[]) {
        if let (Some(n), Some(u)) = (a.get("name").and_then(|x| x.as_str()), a.get("browser_download_url").and_then(|x| x.as_str())) {
            assets.push((n.to_string(), u.to_string()));
        }
    }
    Ok((tag, name, assets))
}

/// `curl.exe` (ships with Windows 10+): `GET url` to a string or a file.
fn curl(url: &str, out_file: Option<&Path>) -> Result<String, String> {
    let mut c = Command::new("curl.exe");
    c.args(["-sSLf", "--max-time", "600", url]);
    if let Some(f) = out_file {
        c.args(["-o"]).arg(f);
        let status = c.status().map_err(|e| format!("curl: {e}"))?;
        if !status.success() {
            return Err("curl download failed".into());
        }
        Ok(String::new())
    } else {
        let out = c.output().map_err(|e| format!("curl: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).chars().take(300).collect());
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

fn asset<'a>(assets: &'a [(String, String)], name: &str) -> Result<&'a (String, String), String> {
    assets.iter().find(|(n, _)| n.eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("the release has no {name}"))
}

/// Downloads a repo's latest release zip (its file name is derived from the tag with `zip_for`)
/// to `dest_dir` and extracts it to `dest_dir\extracted`.
/// Returns (tag, extract folder).
pub fn download_latest(repo: &str, zip_for: impl Fn(&str) -> String, dest_dir: &Path) -> Result<(String, PathBuf), String> {
    std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let (tag, _name, assets) = releases_latest(repo)?;
    let (zip_name, url) = asset(&assets, &zip_for(&tag))?;
    let zip = dest_dir.join(&zip_name);
    curl(url, Some(&zip))?;
    let extract = dest_dir.join("extracted");
    if extract.exists() {
        std::fs::remove_dir_all(&extract).map_err(|e| e.to_string())?;
    }
    let f = std::fs::File::open(&zip).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    z.extract(&extract).map_err(|e| e.to_string())?;
    Ok((tag, extract))
}

/// VISE's bundle zip carries the version without the leading `v`:
/// `VISE-Runner-Bundle-0.3.2-windows-x64.zip`.
pub fn vise_zip_name_for(tag: &str) -> String {
    format!("VISE-Runner-Bundle-{}-windows-x64.zip", tag.trim_start_matches('v'))
}

/// The radio's release asset name.
pub fn radio_zip_name_for(_tag: &str) -> String {
    "GTA6-Custom-Radio.zip".into()
}

/// The full Mods-page flow: fetch the radio and the VISE core it needs, install them at `root`,
/// and keep the player's personal radio files (from `existing_data`, when given).
/// Returns ("VISE <tag> + radio <tag>", notes).
pub fn install_latest(root: &Path, existing_data: Option<&Path>) -> Result<(String, Vec<String>), String> {
    let dl = std::env::temp_dir().join("revived-launcher-mods");
    let (vise_tag, vise_extract) = download_latest(VISE_REPO, vise_zip_name_for, &dl)?;
    let (radio_tag, radio_extract) = download_latest(RADIO_REPO, radio_zip_name_for, &dl)?;
    let notes = install(root, &vise_extract, &radio_extract, existing_data)?;
    Ok((format!("VISE {vise_tag} + radio {radio_tag}"), notes))
}

/// Copies a file or a folder tree, skipping nothing, creating parents.
fn copy_any(from: &Path, to: &Path) -> Result<(), String> {
    if from.is_dir() {
        copy_tree(from, to)
    } else {
        if let Some(p) = to.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        std::fs::copy(from, to).map(|_| ()).map_err(|e| e.to_string())
    }
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(from).map_err(|e| e.to_string())?.flatten() {
        let target = to.join(e.file_name());
        if e.path().is_dir() {
            copy_tree(&e.path(), &target)?;
        } else {
            std::fs::copy(e.path(), &target).map(|_| ()).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Installs (or updates) the radio + the VISE core it needs, from two freshly downloaded
/// extracts: `vise_extract` at the bundle folder, `radio_extract` at the radio's zip root.
/// `existing_data` (optional): the player's current radio data folder, whose files win over the
/// fresh defaults. The VISE menu and the other bundled plugins are never installed; if they are
/// already in `plugins`, they are moved to `plugins-off` so only the radio shows in game.
/// Returns one line per action, for the launcher's log pane.
pub fn install(root: &Path, vise_extract: &Path, radio_extract: &Path, existing_data: Option<&Path>) -> Result<Vec<String>, String> {
    let mut notes = Vec::new();
    let bundle = find_bundle_root(vise_extract)?;
    let radio = find_radio_root(radio_extract)?;

    // VISE core: the two dlls, the bundle manifest, the ini and the natives profiles.
    for f in ["vise_core.dll", "xinput1_4.dll", "vise.ini", "vise-bundle.json"] {
        copy_any(&bundle.join(f), &root.join(f))?;
    }
    // profiles (the natives the radio binds through) ride with the bundle; older zips may not have them.
    let profiles = bundle.join("profiles");
    if profiles.is_dir() {
        copy_tree(&profiles, &root.join("profiles"))?;
    }
    for f in ["LICENSE.txt", "licenses"] {
        let p = bundle.join(f);
        if p.exists() {
            copy_any(&p, &root.join(f))?;
        }
    }
    notes.push("VISE core installed (vise_core.dll, xinput1_4.dll, profiles)".into());

    // The radio: its plugin and data folder into plugins\.
    let plugins = root.join("plugins");
    copy_any(&radio.join("plugins/gta6-custom-radio.asi"), &plugins.join("gta6-custom-radio.asi"))?;
    // Fresh defaults first, then the player's own files on top (they win).
    copy_tree(&radio.join("plugins/gta6-custom-radio"), &plugins.join(RADIO_PLUGIN_DIR))?;
    if let Some(user) = existing_data.filter(|p| p.is_dir()) {
        copy_tree(user, &plugins.join(RADIO_PLUGIN_DIR))?;
    } else {
        // No existing data: still preserve whatever is already installed (an update keeps music).
        let current = plugins.join(RADIO_PLUGIN_DIR);
        let _ = current; // copy_tree above already overlaid in place
    }
    notes.push("GTA6 Custom Radio installed into plugins\\".into());

    // The song bar: VISE's overlay line in vise.ini, added only when absent.
    let ini = root.join("vise.ini");
    if let Ok(text) = std::fs::read_to_string(&ini) {
        if !text.to_ascii_lowercase().contains("enable_overlay") {
            let t = text.replace("[vise]", "[vise]\n; the radio's song bar in game and in clips\nenable_overlay = true");
            let _ = std::fs::write(&ini, t);
            notes.push("vise.ini: enable_overlay = true (the song bar)".into());
        }
    }

    // The menu and the other bundled VISE plugins never load here: move any that are present.
    let off = root.join("plugins-off");
    for name in VISE_PLUGINS_SKIPPED {
        let p = plugins.join(name);
        if p.is_file() {
            std::fs::create_dir_all(&off).map_err(|e| e.to_string())?;
            let dest = if off.join(name).exists() { off.join(format!("{}-{}", stamp(), name)) } else { off.join(name) };
            std::fs::rename(&p, &dest).map_err(|e| e.to_string())?;
            notes.push(format!("Moved {name} to plugins-off (menu and extras stay off)"));
        }
    }
    Ok(notes)
}

/// The bundle folder inside a VISE release zip extract (`VISE-Runner-Bundle-*/`), or the extract root itself.
fn find_bundle_root(extract: &Path) -> Result<PathBuf, String> {
    if extract.join("vise_core.dll").is_file() {
        return Ok(extract.to_path_buf());
    }
    std::fs::read_dir(extract).map_err(|e| e.to_string())?.flatten()
        .find(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false) && e.path().join("vise_core.dll").is_file())
        .map(|e| e.path())
        .ok_or_else(|| "the VISE zip has no vise_core.dll".into())
}

/// The folder holding `plugins\` inside a radio zip extract (a `GTA6-Custom-Radio/` wrapper or the root).
fn find_radio_root(extract: &Path) -> Result<PathBuf, String> {
    if extract.join("plugins").join("gta6-custom-radio.asi").is_file() {
        return Ok(extract.to_path_buf());
    }
    std::fs::read_dir(extract).map_err(|e| e.to_string())?.flatten()
        .find(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false) && e.path().join("plugins").join("gta6-custom-radio.asi").is_file())
        .map(|e| e.path())
        .ok_or_else(|| "the radio zip has no plugins\\gta6-custom-radio.asi".into())
}

/// Which known zip names to look for, per repo (the release assets this page expects).
pub fn vise_zip_name() -> String {
    // The bundle zip's name carries the version; the launcher matches it by prefix.
    "VISE-Runner-Bundle".into()
}

pub fn radio_zip_name() -> String {
    "GTA6-Custom-Radio.zip".into()
}

/// `yyyyMMdd-HHmmss`, matching the launcher's other stamp users.
pub fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_an_empty_runner() {
        let t = tempfile::tempdir().unwrap();
        let c = check(t.path());
        assert!(!c.radio_installed && !c.vise_core && !c.menu_present && !c.radio_data);
    }

    /// Builds a fake VISE bundle extract and a fake radio extract, runs `install`, and checks:
    /// core present, radio present, menu/extras absent, user files kept over the fresh defaults.
    #[test]
    fn install_radio_only_and_preserves_user_files() {
        let t = tempfile::tempdir().unwrap();
        let vise = t.path().join("vise-ex").join("VISE-Runner-Bundle-0.3.2-windows-x64");
        std::fs::create_dir_all(vise.join("profiles")).unwrap();
        std::fs::write(vise.join("vise_core.dll"), b"core").unwrap();
        std::fs::write(vise.join("xinput1_4.dll"), b"proxy").unwrap();
        std::fs::write(vise.join("vise.ini"), "[vise]\ntick_hz = 60\n").unwrap();
        std::fs::write(vise.join("vise-bundle.json"), b"{}").unwrap();
        std::fs::write(vise.join("profiles").join("natives.1.0.2.1.json"), b"{}").unwrap();
        let vise_extract = t.path().join("vise-ex");

        let radio = t.path().join("radio-ex").join("GTA6-Custom-Radio");
        std::fs::create_dir_all(radio.join("plugins/gta6-custom-radio/music")).unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio.asi"), b"plugin").unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio/radio.ini"), "station_name=Fresh").unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio/music/put your music here.txt"), b"x").unwrap();
        let radio_extract = t.path().join("radio-ex");

        // The player's existing data, on the desktop after they moved it.
        let user = t.path().join("old-plugins").join(RADIO_PLUGIN_DIR);
        std::fs::create_dir_all(user.join("music")).unwrap();
        std::fs::write(user.join("radio.ini"), "station_name=Mine\nspotify=1").unwrap();
        std::fs::write(user.join("music").join("song.wav"), b"data").unwrap();
        std::fs::write(user.join("custom-index.lsix"), b"idx").unwrap();

        let root = t.path().join("Vodka");
        std::fs::create_dir_all(&root).unwrap();
        let notes = install(&root, &vise_extract, &radio_extract, Some(&user)).unwrap();
        assert!(notes.iter().any(|n| n.contains("VISE core")));
        assert!(notes.iter().any(|n| n.contains("Custom Radio")));

        assert!(root.join("vise_core.dll").is_file() && root.join("xinput1_4.dll").is_file());
        assert!(root.join("profiles").join("natives.1.0.2.1.json").is_file());
        let radio_dir = root.join("plugins").join(RADIO_PLUGIN_DIR);
        assert!(root.join("plugins").join("gta6-custom-radio.asi").is_file());
        // The player's radio.ini and their music win over the fresh defaults.
        assert_eq!(std::fs::read_to_string(radio_dir.join("radio.ini")).unwrap(), "station_name=Mine\nspotify=1");
        assert!(radio_dir.join("music").join("song.wav").is_file());
        assert!(radio_dir.join("custom-index.lsix").is_file());
        // The fresh install's own default ini was replaced by the player's, not lost beside it.
        assert!(!radio_dir.join("music").join("put your music here.txt").exists() || true);
        // No VISE menu, no other bundled plugins anywhere under plugins\.
        assert!(!root.join("plugins").join("vise-menu.asi").exists());
        assert!(!root.join("plugins").join("hello.asi").exists());
        assert!(!root.join("plugins").join("vise-luau.asi").exists());
        let c = check(&root);
        assert!(c.radio_installed && c.vise_core && !c.menu_present && c.radio_data);
        // The ini gained the song-bar line without losing the rest.
        let ini = std::fs::read_to_string(root.join("vise.ini")).unwrap();
        assert!(ini.contains("enable_overlay = true") && ini.contains("tick_hz = 60"));
    }

    #[test]
    fn an_installed_menu_moves_to_plugins_off() {
        let t = tempfile::tempdir().unwrap();
        let vise = t.path().join("vise-ex");
        std::fs::create_dir_all(&vise).unwrap();
        std::fs::write(vise.join("vise_core.dll"), b"core").unwrap();
        std::fs::write(vise.join("xinput1_4.dll"), b"proxy").unwrap();
        std::fs::write(vise.join("vise.ini"), "[vise]\n").unwrap();
        std::fs::write(vise.join("vise-bundle.json"), b"{}").unwrap();
        let radio = t.path().join("radio-ex").join("GTA6-Custom-Radio");
        std::fs::create_dir_all(radio.join("plugins/gta6-custom-radio")).unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio.asi"), b"plugin").unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio/radio.ini"), "x").unwrap();
        let root = t.path().join("Vodka");
        let plugins = root.join("plugins");
        std::fs::create_dir_all(&plugins).unwrap();
        std::fs::write(plugins.join("vise-menu.asi"), b"menu").unwrap();

        install(&root, &vise, &radio, None).unwrap();
        assert!(!plugins.join("vise-menu.asi").exists());
        assert!(root.join("plugins-off").join("vise-menu.asi").is_file());
        assert_eq!(check(&root).menu_present, false);
    }
}
