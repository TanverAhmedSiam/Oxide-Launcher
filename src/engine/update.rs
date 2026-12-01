//! Updates: looks for a newer release on the project's GitHub page and downloads its installer.
use super::download::{self, Job};
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub const RELEASES_API: &str = "https://api.github.com/repos/TanverAhmedSiam/Oxide-Launcher/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/TanverAhmedSiam/Oxide-Launcher/releases";
/// Only files from this project's own releases are ever downloaded and started.
const DOWNLOAD_PREFIX: &str = "https://github.com/TanverAhmedSiam/Oxide-Launcher/releases/download/";

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub page_url: String,
    pub asset_name: String,
    pub url: String,
    pub size: u64,
    pub sha256: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    /// GitHub adds "sha256:<hex>" to release files.
    #[serde(default)]
    digest: Option<String>,
}

fn parse_version(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(|c| c == 'v' || c == 'V')
        .split(|c| c == '-' || c == '+')
        .next()
        .unwrap_or("")
        .split('.')
        .map(|p| p.parse::<u64>().unwrap_or(0))
        .collect()
}

/// True when `candidate` (for example "v1.2.0") is newer than `current` ("1.1.0").
pub fn is_newer(candidate: &str, current: &str) -> bool {
    let (a, b) = (parse_version(candidate), parse_version(current));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    false
}

/// Asks GitHub for the latest release. `Ok(None)` means you are up to date.
pub async fn check(client: &reqwest::Client) -> Result<Option<UpdateInfo>> {
    let text = client
        .get(RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .context("could not reach GitHub")?
        .text()
        .await?;
    let rel: Release = serde_json::from_str(&text)?;
    if !is_newer(&rel.tag_name, current_version()) {
        return Ok(None);
    }
    let asset = rel
        .assets
        .iter()
        .find(|a| {
            let n = a.name.to_lowercase();
            n.ends_with(".exe") && n.contains("setup") && a.browser_download_url.starts_with(DOWNLOAD_PREFIX)
        })
        .context("the new release has no installer file")?;

    let mut sha256 = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .map(|s| s.to_lowercase());
    if sha256.is_none() {
        // Optional checksum file next to the installer: <installer name>.sha256
        let want = format!("{}.sha256", asset.name);
        if let Some(c) = rel
            .assets
            .iter()
            .find(|a| a.name == want && a.browser_download_url.starts_with(DOWNLOAD_PREFIX))
        {
            if let Ok(r) = client.get(&c.browser_download_url).send().await.and_then(|r| r.error_for_status()) {
                if let Ok(t) = r.text().await {
                    sha256 = t.split_whitespace().next().map(|s| s.to_lowercase());
                }
            }
        }
    }
    Ok(Some(UpdateInfo {
        version: rel.tag_name.trim_start_matches(|c| c == 'v' || c == 'V').to_string(),
        page_url: rel.html_url,
        asset_name: asset.name.clone(),
        url: asset.browser_download_url.clone(),
        size: asset.size,
        sha256,
    }))
}

/// Downloads the installer to a temporary folder and verifies its checksum when one is known.
pub async fn download(
    client: &reqwest::Client,
    info: &UpdateInfo,
    on_bytes: &(dyn Fn(u64, u64) + Sync),
) -> Result<PathBuf> {
    if !info.url.starts_with(DOWNLOAD_PREFIX) {
        bail!("unexpected download address");
    }
    let name = Path::new(&info.asset_name).file_name().context("bad file name")?.to_owned();
    let dir = std::env::temp_dir().join("OxideLauncherUpdate");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(&name);
    let _ = std::fs::remove_file(&path);
    download::fetch_retry_cb(client, &Job { url: info.url.clone(), path: path.clone(), sha1: None }, on_bytes).await?;

    if let Some(want) = info.sha256.clone() {
        let p2 = path.clone();
        let ok = tokio::task::spawn_blocking(move || -> Result<bool> {
            let mut h = Sha256::new();
            std::io::copy(&mut std::fs::File::open(&p2)?, &mut h)?;
            Ok(hex::encode(h.finalize()).eq_ignore_ascii_case(&want))
        })
        .await??;
        if !ok {
            let _ = std::fs::remove_file(&path);
            bail!("the downloaded update is damaged (checksum mismatch)");
        }
    }
    Ok(path)
}

/// Starts the installer in "update" mode: it shows a small progress window, replaces the files
/// and starts the launcher again. The caller should exit right after this.
pub fn launch_installer(path: &Path) -> Result<()> {
    std::process::Command::new(path)
        .args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS", "/UPDATE=1"])
        .spawn()
        .context("could not start the installer")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn compares_versions() {
        assert!(is_newer("v1.1.0", "1.0.1"));
        assert!(is_newer("1.0.10", "1.0.9"));
        assert!(!is_newer("v1.0.1", "1.0.1"));
        assert!(!is_newer("1.0.0", "1.0.1"));
        assert!(is_newer("2.0", "1.9.9"));
    }
}
