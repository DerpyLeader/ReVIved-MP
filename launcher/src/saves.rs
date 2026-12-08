//! Saves: which save the game starts from, and what is in one.
//!
//! The game keeps its saves under `<data>\7952987A\saves\<user>\<config>\<container>\v<N>\` (larp's data folder is
//! `Larp\data`). A "save" here is the whole `<user>` folder, `0009000000000001`, as `Join-Larp.ps1` copies it.
//! Each container's newest `v<N>` has a `manifest` (u32 LE length-prefixed UTF-8 strings: name, display name, blob
//! names) and blobs `0`, `1`, ...; the "Save Game Data" blob starts `ASAV` with the slot's title as UTF-16 at byte
//! 40 (xVIce 1.x `src/Saves.cs`).

use std::io;
use std::path::{Path, PathBuf};

pub const TITLE_ID: &str = "7952987A";
pub const USER: &str = "0009000000000001";

/// larp's saves folder (`Larp\data\7952987A\saves`).
pub fn larp_saves(larp_root: &Path) -> PathBuf {
    larp_root.join("data").join(TITLE_ID).join("saves")
}

/// One save slot in a save.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    /// The title the game's load menu shows, when it reads.
    pub title: Option<String>,
    pub name: String,
    pub display: String,
    pub version: u32,
    /// Newest file time, seconds since 1970.
    pub modified: u64,
}

impl Slot {
    pub fn label(&self) -> String {
        self.title.clone().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| self.display.clone())
    }
}

/// The slots in a `0009000000000001` folder, newest first.
pub fn slots(user: &Path) -> Vec<Slot> {
    let mut out = Vec::new();
    let Ok(configs) = std::fs::read_dir(user) else { return out };
    for config in configs.flatten().filter(|e| e.path().is_dir()) {
        let Ok(containers) = std::fs::read_dir(config.path()) else { continue };
        for c in containers.flatten() {
            let name = c.file_name().to_string_lossy().into_owned();
            if !c.path().is_dir() || !name.contains('~') || name.ends_with(".gone") {
                continue;
            }
            if let Some(s) = read_container(&c.path()) {
                out.push(s);
            }
        }
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    out
}

fn version_number(name: &str) -> Option<u32> {
    let n: u32 = name.strip_prefix('v')?.parse().ok()?;
    (n > 0 && format!("v{n}") == name).then_some(n)
}

fn read_container(folder: &Path) -> Option<Slot> {
    let mut versions: Vec<u32> = std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| version_number(&e.file_name().to_string_lossy()))
        .collect();
    versions.sort_unstable_by(|a, b| b.cmp(a));
    for n in versions {
        let dir = folder.join(format!("v{n}"));
        let Some(names) = std::fs::read(dir.join("manifest")).ok().and_then(|b| manifest(&b)) else { continue };
        let blobs = &names[2..];
        let data = blobs.iter().position(|b| b == "Save Game Data").unwrap_or(0);
        let title = std::fs::read(dir.join(data.to_string())).ok().and_then(|b| title(&b));
        let modified = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.flatten()
                    .filter_map(|e| e.metadata().ok()?.modified().ok())
                    .filter_map(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .max()
                    .unwrap_or(0)
            })
            .unwrap_or(0);
        return Some(Slot { title, name: names[0].clone(), display: names[1].clone(), version: n, modified });
    }
    None
}

/// The manifest's strings (at least name and display name), or None when it doesn't read.
pub fn manifest(b: &[u8]) -> Option<Vec<String>> {
    let mut list = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let n = u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize;
        i += 4;
        list.push(String::from_utf8_lossy(b.get(i..i + n)?).into_owned());
        i += n;
    }
    (list.len() >= 2).then_some(list)
}

/// The slot title in a "Save Game Data" blob: UTF-16 LE from byte 40 of an `ASAV` header, up to a NUL.
pub fn title(head: &[u8]) -> Option<String> {
    if head.len() < 42 || &head[..4] != b"ASAV" {
        return None;
    }
    let units: Vec<u16> = head[40..head.len().min(300)]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&u| u != 0)
        .take(120)
        .collect();
    let s = String::from_utf16_lossy(&units);
    (!s.trim().is_empty()).then_some(s)
}

/// The `0009000000000001` folder in a picked folder: the folder itself, the one in it, or one up to two levels
/// further down (`Join-Larp.ps1`'s rule).
pub fn find_user(picked: &Path) -> Option<PathBuf> {
    if picked.file_name().is_some_and(|n| n == USER) && picked.is_dir() {
        return Some(picked.to_path_buf());
    }
    let direct = picked.join(USER);
    if direct.is_dir() {
        return Some(direct);
    }
    for a in std::fs::read_dir(picked).ok()?.flatten().filter(|e| e.path().is_dir()) {
        if a.path().join(USER).is_dir() {
            return Some(a.path().join(USER));
        }
        for b in std::fs::read_dir(a.path()).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
            if b.path().join(USER).is_dir() {
                return Some(b.path().join(USER));
            }
        }
    }
    None
}

/// A save to start from: a folder, or a `.zip` with the folder in it.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveSource {
    pub path: PathBuf,
    /// The `0009000000000001` folder (for a zip: unpacked into the launcher's cache).
    pub user: PathBuf,
    pub slots: Vec<Slot>,
}

impl SaveSource {
    pub fn is_zip(&self) -> bool {
        is_zip_path(&self.path)
    }
    /// One line for a list: the newest slot's title, else the file or folder name.
    pub fn label(&self) -> String {
        let name = self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match self.slots.first() {
            Some(s) => format!("{}  ({name})", s.label()),
            None => name,
        }
    }
}

pub fn is_zip_path(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"))
}

/// Reads a save source; zips are unpacked under `cache` (one folder per zip path, size and time, so a changed
/// zip is unpacked again).
pub fn open(path: &Path, cache: &Path) -> io::Result<SaveSource> {
    let user = if is_zip_path(path) {
        let meta = std::fs::metadata(path)?;
        let stamp = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        let key = format!("{:016x}-{}-{stamp}", fnv(path.to_string_lossy().as_bytes()), meta.len());
        let out = cache.join(key);
        if !out.is_dir() {
            let tmp = cache.join(format!("unpacking-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&tmp);
            std::fs::create_dir_all(&tmp)?;
            let mut zip = zip::ZipArchive::new(std::fs::File::open(path)?).map_err(io::Error::other)?;
            zip.extract(&tmp).map_err(io::Error::other)?;
            std::fs::rename(&tmp, &out)?;
        }
        find_user(&out)
    } else {
        find_user(path)
    };
    let user = user.ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, format!("no {USER} folder in {}", path.display()))
    })?;
    let slots = slots(&user);
    Ok(SaveSource { path: path.to_path_buf(), user, slots })
}

fn fnv(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, &x| (h ^ u64::from(x)).wrapping_mul(0x100_0000_01b3))
}

/// Saves the launcher suggests: folders under `Downloads\revived\saves` that hold a save, and the boat save zip
/// the ReVIved runner uses (`Downloads\0009000000000001.zip`).
pub fn suggestions() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(home) = crate::home_dir() {
        let dl = home.join("Downloads");
        if let Ok(rd) = std::fs::read_dir(dl.join("revived").join("saves")) {
            for e in rd.flatten() {
                if e.path().join(USER).is_dir() || is_zip_path(&e.path()) {
                    v.push(e.path());
                }
            }
        }
        let boat = dl.join(format!("{USER}.zip"));
        if boat.is_file() {
            v.push(boat);
        }
        let house = dl.join("house-save");
        if find_user(&house).is_some() {
            v.push(house);
        }
    }
    v
}

/// Copies a folder tree.
pub fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let target = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &target)?;
        } else {
            std::fs::copy(e.path(), &target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Writes a save like the game does: one container with v1 and v2, the title in v2's data blob.
    pub(crate) fn make_save(root: &Path, title_text: &str) -> PathBuf {
        let user = root.join(USER);
        let v2 = user.join("cfg").join("SGTA60000~1").join("v2");
        std::fs::create_dir_all(&v2).unwrap();
        std::fs::create_dir_all(user.join("cfg").join("SGTA60000~1").join("v1")).unwrap();
        let mut m = Vec::new();
        for s in ["SGTA60000", "Save 1", "Thumbnail", "Save Game Data"] {
            m.extend_from_slice(&(s.len() as u32).to_le_bytes());
            m.extend_from_slice(s.as_bytes());
        }
        std::fs::write(v2.join("manifest"), m).unwrap();
        let mut head = b"ASAV".to_vec();
        head.resize(40, 0);
        for u in title_text.encode_utf16() {
            head.extend_from_slice(&u.to_le_bytes());
        }
        head.extend_from_slice(&[0, 0, 1, 2, 3]);
        std::fs::write(v2.join("1"), head).unwrap();
        std::fs::write(v2.join("0"), b"thumb").unwrap();
        user
    }

    #[test]
    fn reads_slot_titles() {
        let t = tempfile::tempdir().unwrap();
        let user = make_save(t.path(), "Vice City – Ocean Drive");
        let s = slots(&user);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].title.as_deref(), Some("Vice City – Ocean Drive"));
        assert_eq!((s[0].version, s[0].display.as_str()), (2, "Save 1"));
    }

    #[test]
    fn finds_the_user_folder_like_join_larp() {
        let t = tempfile::tempdir().unwrap();
        let deep = t.path().join("my saves").join("boat");
        let user = make_save(&deep, "Boat");
        assert_eq!(find_user(&user).as_deref(), Some(user.as_path()));
        assert_eq!(find_user(&deep).as_deref(), Some(user.as_path()));
        assert_eq!(find_user(&t.path().join("my saves")).as_deref(), Some(user.as_path()));
        assert_eq!(find_user(t.path()), Some(user.clone()));
    }

    #[test]
    fn opens_a_zip() {
        let t = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        make_save(src.path(), "Zipped");
        let zip_path = t.path().join("boat.zip");
        {
            let mut w = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
            fn add(w: &mut zip::ZipWriter<std::fs::File>, base: &Path, dir: &Path) {
                for e in std::fs::read_dir(dir).unwrap().flatten() {
                    let rel = e.path().strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
                    if e.path().is_dir() {
                        w.add_directory(rel, zip::write::SimpleFileOptions::default()).unwrap();
                        add(w, base, &e.path());
                    } else {
                        w.start_file(rel, zip::write::SimpleFileOptions::default()).unwrap();
                        std::io::Write::write_all(w, &std::fs::read(e.path()).unwrap()).unwrap();
                    }
                }
            }
            add(&mut w, src.path(), src.path());
            w.finish().unwrap();
        }
        let cache = t.path().join("cache");
        let s = open(&zip_path, &cache).unwrap();
        assert!(s.is_zip());
        assert_eq!(s.slots[0].title.as_deref(), Some("Zipped"));
        assert!(s.label().starts_with("Zipped"));
        // Opened again: the same unpacked folder.
        assert_eq!(open(&zip_path, &cache).unwrap().user, s.user);
    }

    #[test]
    fn title_needs_asav() {
        assert_eq!(title(b"JSAV0000000000000000000000000000000000000000"), None);
        assert_eq!(manifest(&[1, 0, 0]), None);
    }
}
