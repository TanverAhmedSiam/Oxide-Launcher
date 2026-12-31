//! Modpack import: Modrinth packs (.mrpack) and CurseForge packs (.zip).
//! The pack gets its own game folder (instances/<name>); the right Minecraft version and
//! loader are installed, the pack's files are downloaded and its "overrides" are copied in.
use super::config::Modpack;
use super::download::{self, Job};
use super::install;
use super::loaders::{self, Loader};
use super::paths::Paths;
use super::versions::Manifest;
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

// ---------- Modrinth (.mrpack) ----------
#[derive(Deserialize)]
struct MrIndex {
    name: String,
    #[serde(default)]
    files: Vec<MrFile>,
    #[serde(default)]
    dependencies: HashMap<String, String>,
}
#[derive(Deserialize)]
struct MrFile {
    path: String,
    #[serde(default)]
    hashes: HashMap<String, String>,
    #[serde(default)]
    env: Option<MrEnv>,
    #[serde(default)]
    downloads: Vec<String>,
}
#[derive(Deserialize)]
struct MrEnv {
    client: Option<String>,
}

// ---------- CurseForge (manifest.json) ----------
#[derive(Deserialize)]
struct CfManifest {
    name: String,
    minecraft: CfMc,
    #[serde(default)]
    files: Vec<CfPackFile>,
    #[serde(default)]
    overrides: String,
}
#[derive(Deserialize)]
struct CfMc {
    version: String,
    #[serde(rename = "modLoaders", default)]
    mod_loaders: Vec<CfLoader>,
}
#[derive(Deserialize)]
struct CfLoader {
    id: String,
    #[serde(default)]
    primary: bool,
}
#[derive(Deserialize)]
struct CfPackFile {
    #[serde(rename = "fileID")]
    file_id: u64,
}
#[derive(Deserialize)]
struct CfFilesResp {
    data: Vec<CfFileInfo>,
}
#[derive(Deserialize)]
struct CfFileInfo {
    id: u64,
    #[serde(rename = "fileName")]
    file_name: String,
    #[serde(rename = "downloadUrl")]
    download_url: Option<String>,
    #[serde(default)]
    hashes: Vec<CfHash>,
}
#[derive(Deserialize)]
struct CfHash {
    value: String,
    algo: u32,
}

enum Pack {
    Modrinth(MrIndex),
    Curse(CfManifest),
}

pub struct ImportResult {
    pub pack: Modpack,
    /// Anything the user should know (files that could not be downloaded, ...).
    pub note: String,
}

/// Where Modrinth packs may download from (the .mrpack rules).
const ALLOWED_HOSTS: [&str; 4] = [
    "https://cdn.modrinth.com/",
    "https://github.com/",
    "https://raw.githubusercontent.com/",
    "https://gitlab.com/",
];

fn read_pack(path: &Path) -> Result<Pack> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(path)?)?;
    {
        if let Ok(mut f) = z.by_name("modrinth.index.json") {
            let mut s = String::new();
            f.read_to_string(&mut s)?;
            return Ok(Pack::Modrinth(serde_json::from_str(&s).context("the modpack's index is damaged")?));
        }
    }
    {
        if let Ok(mut f) = z.by_name("manifest.json") {
            let mut s = String::new();
            f.read_to_string(&mut s)?;
            return Ok(Pack::Curse(serde_json::from_str(&s).context("the modpack's manifest is damaged")?));
        }
    }
    bail!("This file is not a Modrinth (.mrpack) or CurseForge modpack.")
}

fn mr_loader(deps: &HashMap<String, String>) -> Option<(Loader, String)> {
    for (key, l) in [
        ("fabric-loader", Loader::Fabric),
        ("quilt-loader", Loader::Quilt),
        ("neoforge", Loader::NeoForge),
        ("forge", Loader::Forge),
    ] {
        if let Some(v) = deps.get(key) {
            return Some((l, v.clone()));
        }
    }
    None
}

fn cf_loader(mc: &CfMc) -> Option<(Loader, String)> {
    let l = mc.mod_loaders.iter().find(|l| l.primary).or(mc.mod_loaders.first())?;
    let (name, ver) = l.id.split_once('-')?;
    let loader = match name {
        "fabric" => Loader::Fabric,
        "quilt" => Loader::Quilt,
        "forge" => Loader::Forge,
        "neoforge" => Loader::NeoForge,
        _ => return None,
    };
    Some((loader, ver.to_string()))
}

fn safe_folder(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let s = s.trim().trim_matches('.').to_string();
    if s.is_empty() {
        "Modpack".to_string()
    } else {
        s
    }
}

/// A relative path that stays inside the game folder (no "..", no drive letters).
fn safe_rel(p: &str) -> Option<PathBuf> {
    let path = Path::new(p);
    if path.is_absolute() {
        return None;
    }
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::Normal(x) => out.push(x),
            Component::CurDir => {}
            _ => return None,
        }
    }
    if out.as_os_str().is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Copies the pack's "overrides" folders (configs, scripts, options...) into the game folder.
fn extract_overrides(zip_path: &Path, folders: &[String], dest: &Path) -> Result<usize> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(zip_path)?)?;
    let mut n = 0;
    for folder in folders {
        for i in 0..z.len() {
            let mut f = z.by_index(i)?;
            let Some(rel) = f.enclosed_name() else { continue }; // blocks zip-slip
            let Ok(sub) = rel.strip_prefix(folder) else { continue };
            if sub.as_os_str().is_empty() {
                continue;
            }
            let out = dest.join(sub);
            if f.is_dir() {
                std::fs::create_dir_all(&out)?;
                continue;
            }
            if let Some(p) = out.parent() {
                std::fs::create_dir_all(p)?;
            }
            let mut o = std::fs::File::create(&out)?;
            std::io::copy(&mut f, &mut o)?;
            n += 1;
        }
    }
    Ok(n)
}

pub async fn import(
    client: &reqwest::Client,
    paths: &Paths,
    cf_key: Option<&str>,
    manifest: &Manifest,
    file: &Path,
    on_progress: impl Fn(usize, usize),
    status: &(dyn Fn(&str) + Sync),
) -> Result<ImportResult> {
    let fp = file.to_path_buf();
    let pack = tokio::task::spawn_blocking(move || read_pack(&fp)).await??;

    let (name, mc, loader) = match &pack {
        Pack::Modrinth(i) => (
            i.name.clone(),
            i.dependencies.get("minecraft").cloned().context("the modpack does not say which Minecraft version it needs")?,
            mr_loader(&i.dependencies),
        ),
        Pack::Curse(m) => (m.name.clone(), m.minecraft.version.clone(), cf_loader(&m.minecraft)),
    };

    let entry = manifest
        .versions
        .iter()
        .find(|v| v.id == mc)
        .cloned()
        .with_context(|| format!("Minecraft {mc} is not in the version list (are you online?)"))?;

    // 1. Minecraft + loader
    status(&format!("Installing Minecraft {mc}…"));
    match &loader {
        Some((l, v)) => {
            status(&format!("Installing {} {v} for {mc}. This can take a few minutes…", l.name()));
            loaders::install_loader_pinned(client, paths, &entry, *l, Some(v.as_str()), &on_progress).await?
        }
        None => {
            if !paths.is_installed(&mc) {
                install::install(client, paths, &entry, &on_progress).await?;
            }
        }
    }

    // 2. its own game folder
    let base = safe_folder(&name);
    let mut folder = base.clone();
    let mut n = 2;
    while paths.instances_dir.join(&folder).exists() {
        folder = format!("{base} {n}");
        n += 1;
    }
    let inst = paths.instances_dir.join(&folder);
    std::fs::create_dir_all(&inst)?;

    // 3. the pack's files
    let mut jobs: Vec<Job> = Vec::new();
    let mut note = String::new();
    let override_folders: Vec<String>;
    match &pack {
        Pack::Modrinth(idx) => {
            let mut skipped = 0;
            for f in &idx.files {
                if f.env.as_ref().and_then(|e| e.client.as_deref()) == Some("unsupported") {
                    continue; // server-only file
                }
                let rel = safe_rel(&f.path).with_context(|| format!("the modpack has an unsafe file path: {}", f.path))?;
                let Some(url) = f.downloads.iter().find(|u| ALLOWED_HOSTS.iter().any(|h| u.starts_with(h))) else {
                    skipped += 1;
                    continue;
                };
                jobs.push(Job { url: url.clone(), path: inst.join(rel), sha1: f.hashes.get("sha1").cloned() });
            }
            if skipped > 0 {
                note = format!("{skipped} file(s) had no allowed download address and were skipped.");
            }
            override_folders = vec!["overrides".to_string(), "client-overrides".to_string()];
        }
        Pack::Curse(m) => {
            let key = cf_key.context("This is a CurseForge modpack. Add your CurseForge API key in Settings, Launcher, then try again.")?;
            let ids: Vec<u64> = m.files.iter().map(|f| f.file_id).collect();
            let mut manual = 0;
            for chunk in ids.chunks(100) {
                let body = serde_json::json!({ "fileIds": chunk }).to_string();
                let text = client
                    .post("https://api.curseforge.com/v1/mods/files")
                    .header("x-api-key", key)
                    .header("Content-Type", "application/json")
                    .body(body)
                    .send()
                    .await
                    .and_then(|r| r.error_for_status())
                    .context("could not ask CurseForge about the pack's files")?
                    .text()
                    .await?;
                let resp: CfFilesResp = serde_json::from_str(&text)?;
                for f in resp.data {
                    let Some(url) = f.download_url else {
                        manual += 1; // the author blocks downloads outside CurseForge
                        continue;
                    };
                    let lower = f.file_name.to_lowercase();
                    let dir = if lower.ends_with(".zip") { "resourcepacks" } else { "mods" };
                    let Some(rel) = safe_rel(&f.file_name) else { continue };
                    let _ = f.id;
                    jobs.push(Job {
                        url,
                        path: inst.join(dir).join(rel),
                        sha1: f.hashes.iter().find(|h| h.algo == 1).map(|h| h.value.clone()),
                    });
                }
            }
            if manual > 0 {
                note = format!("{manual} mod(s) can only be downloaded from the CurseForge website and were skipped.");
            }
            override_folders = vec![if m.overrides.is_empty() { "overrides".to_string() } else { m.overrides.clone() }];
        }
    }
    status(&format!("Downloading {} files…", jobs.len()));
    download::fetch_all(client, jobs, &on_progress).await?;

    // 4. overrides (configs, options, ...)
    status("Copying the pack's settings…");
    let (fp, dest) = (file.to_path_buf(), inst.clone());
    tokio::task::spawn_blocking(move || extract_overrides(&fp, &override_folders, &dest)).await??;

    Ok(ImportResult {
        pack: Modpack {
            name,
            folder,
            mc,
            loader: loader.as_ref().map(|(l, _)| l.slug().to_string()).unwrap_or_default(),
            loader_version: loader.map(|(_, v)| v).unwrap_or_default(),
        },
        note,
    })
}
