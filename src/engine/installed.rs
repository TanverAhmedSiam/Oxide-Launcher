//! Which versions are installed, read straight from disk (so it works offline and instantly).
use super::paths::Paths;
use std::collections::HashSet;

#[derive(Clone)]
pub struct InstalledVersion {
    pub id: String,
    /// "release" | "snapshot" | "old_beta" | "old_alpha"
    pub kind: String,
    pub release_time: String,
}

#[derive(Default)]
pub struct InstalledScan {
    /// Every installed profile id: "1.20.1", "1.20.1-fabric", ...
    pub ids: HashSet<String>,
    /// The base game versions among them, newest first.
    pub versions: Vec<InstalledVersion>,
}

pub fn scan(paths: &Paths) -> InstalledScan {
    let mut out = InstalledScan::default();
    let Ok(rd) = std::fs::read_dir(paths.root.join("versions")) else { return out };
    for e in rd.flatten() {
        if !e.path().is_dir() {
            continue;
        }
        let id = e.file_name().to_string_lossy().to_string();
        if !paths.is_installed(&id) {
            continue;
        }
        out.ids.insert(id.clone());
        let Ok(data) = std::fs::read(paths.version_json(&id)) else { continue };
        let Ok(v) = serde_json::from_slice::<serde_json::Value>(&data) else { continue };
        if v.get("inheritsFrom").is_some() {
            continue; // a loader profile, not a base version
        }
        out.versions.push(InstalledVersion {
            id,
            kind: v.get("type").and_then(|x| x.as_str()).unwrap_or("release").to_string(),
            release_time: v.get("releaseTime").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        });
    }
    out.versions.sort_by(|a, b| b.release_time.cmp(&a.release_time));
    out
}

/// Total size in bytes of a folder (0 if it does not exist).
pub fn dir_size(path: &std::path::Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() {
                stack.push(e.path());
            } else if let Ok(m) = e.metadata() {
                total += m.len();
            }
        }
    }
    total
}

/// "1.20.1-fabric" -> ("1.20.1", Some("fabric")); "1.20.1" -> ("1.20.1", None).
pub fn split_profile(id: &str) -> (String, Option<&'static str>) {
    for slug in ["neoforge", "optifine", "fabric", "quilt", "forge"] {
        if let Some(base) = id.strip_suffix(&format!("-{slug}")) {
            return (base.to_string(), Some(slug));
        }
    }
    (id.to_string(), None)
}

/// Loader profiles that are built on this base version (they break if the base is removed).
pub fn dependents(scan: &InstalledScan, base: &str) -> Vec<String> {
    let mut v: Vec<String> = scan
        .ids
        .iter()
        .filter(|id| {
            let (b, l) = split_profile(id);
            l.is_some() && b == base
        })
        .cloned()
        .collect();
    v.sort();
    v
}

/// Removes a version's game files. With `with_data` also its game folder (worlds, mods, settings).
/// Shared libraries and assets are kept, other versions may use them.
pub fn remove_version(paths: &Paths, id: &str, with_data: bool) -> std::io::Result<()> {
    let vdir = paths.version_dir(id);
    if vdir.exists() {
        std::fs::remove_dir_all(&vdir)?;
    }
    if with_data {
        let idir = paths.instance(id);
        if idir.exists() {
            std::fs::remove_dir_all(&idir)?;
        }
    }
    Ok(())
}
