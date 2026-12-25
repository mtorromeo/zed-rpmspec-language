//! specls, from the `PATH`, or else its latest release.

use std::fs;

use zed_extension_api::{
    self as zed, Architecture, DownloadedFileType, GithubReleaseOptions, LanguageServerId,
    LanguageServerInstallationStatus as Status, Os, Result,
};

pub const NAME: &str = "specls";
const REPOSITORY: &str = "glehmann/specls";

#[derive(Default)]
pub struct Specls {
    /// The binary downloaded, once found.
    downloaded: Option<String>,
}

impl Specls {
    /// The binary of the latest release, downloaded unless it is there already. When that fails,
    /// like offline, the one downloaded before, if any.
    pub fn download(&mut self, id: &LanguageServerId) -> Result<String> {
        if let Some(path) = self.downloaded.as_ref().filter(|path| is_file(path)) {
            return Ok(path.clone());
        }
        let (os, arch) = zed::current_platform();
        let target = match (os, arch) {
            (Os::Linux, Architecture::X8664) => "x86_64-unknown-linux-musl",
            (Os::Linux, Architecture::Aarch64) => "aarch64-unknown-linux-musl",
            (Os::Mac, Architecture::X8664) => "x86_64-apple-darwin",
            (Os::Mac, Architecture::Aarch64) => "aarch64-apple-darwin",
            // Windows runs it on arm64 too.
            (Os::Windows, Architecture::X8664 | Architecture::Aarch64) => "x86_64-pc-windows-msvc",
            _ => return Err("specls has no binary for this system".into()),
        };
        let binary = if os == Os::Windows {
            "specls.exe"
        } else {
            "specls"
        };
        match latest(id, target, binary) {
            Ok(path) => {
                self.downloaded = Some(path.clone());
                Ok(path)
            }
            // Not kept, to look for the latest release again at the next start.
            Err(error) => installed(target, binary)
                .inspect(|path| eprintln!("specls: {error}; running {path}"))
                .ok_or(error),
        }
    }
}

/// The path of `binary` in the latest release for `target`, downloaded unless it is there already.
fn latest(id: &LanguageServerId, target: &str, binary: &str) -> Result<String> {
    zed::set_language_server_installation_status(id, &Status::CheckingForUpdate);
    let release = zed::latest_github_release(
        REPOSITORY,
        GithubReleaseOptions {
            require_assets: true,
            pre_release: false,
        },
    )?;
    let name = format!("{NAME}-{}-{target}", release.version);
    let path = format!("{name}/{binary}");
    if is_file(&path) {
        return Ok(path);
    }
    let archive = format!("{name}.tar.gz");
    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == archive)
        .ok_or_else(|| format!("specls {} has no {archive}", release.version))?;
    zed::set_language_server_installation_status(id, &Status::Downloading);
    // Renamed once complete, for an interrupted installation not to be taken for a good one.
    let partial = format!("{name}.partial");
    fs::remove_dir_all(&partial).ok();
    zed::download_file(&asset.download_url, &partial, DownloadedFileType::GzipTar)?;
    zed::make_file_executable(&format!("{partial}/{binary}"))?;
    fs::remove_dir_all(&name).ok();
    fs::rename(&partial, &name).map_err(|e| format!("installing {name}: {e}"))?;
    for old in directories().filter(|old| *old != name) {
        fs::remove_dir_all(old).ok();
    }
    Ok(path)
}

/// The path of `binary` in the latest version for `target` among those downloaded before.
fn installed(target: &str, binary: &str) -> Option<String> {
    let version = |name: &str| -> Option<Vec<u32>> {
        let version = name.strip_prefix("specls-")?.strip_suffix(target)?;
        let numbers = version.strip_suffix('-')?.split('.');
        numbers.map(|number| number.parse().ok()).collect()
    };
    directories()
        .filter_map(|name| Some((version(&name)?, format!("{name}/{binary}"))))
        .filter(|(_, path)| is_file(path))
        .max()
        .map(|(_, path)| path)
}

/// The directories of the versions of specls, in the working directory of the extension.
fn directories() -> impl Iterator<Item = String> {
    fs::read_dir(".")
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with("specls-"))
}

fn is_file(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file())
}
