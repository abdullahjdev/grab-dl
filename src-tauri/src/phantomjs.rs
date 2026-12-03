//! Optional PhantomJS, needed by a few yt-dlp extractors.
//!
//! It isn't bundled: Grab offers a one-click install when a site needs it. The official
//! 2.1.1 builds are pinned by SHA-256 (the checksums published on phantomjs.org/download)
//! and placed in Grab's tools folder, which is prepended to yt-dlp's PATH so its
//! `check_executable("phantomjs")` lookup finds it.

use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::error::{AppResult, ErrorInfo, Hint};
use crate::tools::{self, exe_name, Stage, ToolDirs, ToolKind, ToolProgress};

pub const VERSION: &str = "2.1.1";

/// A pinned download: official location first, then a byte-identical mirror.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pin {
    pub file: &'static str,
    pub sha256: &'static str,
    pub urls: [&'static str; 2],
    /// Path of the executable inside the archive.
    pub inner: &'static str,
    /// Approximate download size in MB, for the UI copy.
    pub size_mb: u32,
}

const LINUX_X64: Pin = Pin {
    file: "phantomjs-2.1.1-linux-x86_64.tar.bz2",
    sha256: "86dd9a4bf4aee45f1a84c9f61cf1947c1d6dce9b9e8d2a907105da7852460d2f",
    urls: [
        "https://bitbucket.org/ariya/phantomjs/downloads/phantomjs-2.1.1-linux-x86_64.tar.bz2",
        "https://github.com/Medium/phantomjs/releases/download/v2.1.1/phantomjs-2.1.1-linux-x86_64.tar.bz2",
    ],
    inner: "phantomjs-2.1.1-linux-x86_64/bin/phantomjs",
    size_mb: 23,
};

const MACOS: Pin = Pin {
    file: "phantomjs-2.1.1-macosx.zip",
    sha256: "538cf488219ab27e309eafc629e2bcee9976990fe90b1ec334f541779150f8c1",
    urls: [
        "https://bitbucket.org/ariya/phantomjs/downloads/phantomjs-2.1.1-macosx.zip",
        "https://github.com/Medium/phantomjs/releases/download/v2.1.1/phantomjs-2.1.1-macosx.zip",
    ],
    inner: "phantomjs-2.1.1-macosx/bin/phantomjs",
    size_mb: 17,
};

const WINDOWS_X64: Pin = Pin {
    file: "phantomjs-2.1.1-windows.zip",
    sha256: "d9fb05623d6b26d3654d008eab3adafd1f6350433dfd16138c46161f42c7dcc8",
    urls: [
        "https://bitbucket.org/ariya/phantomjs/downloads/phantomjs-2.1.1-windows.zip",
        "https://github.com/Medium/phantomjs/releases/download/v2.1.1/phantomjs-2.1.1-windows.zip",
    ],
    inner: "phantomjs-2.1.1-windows/bin/phantomjs.exe",
    size_mb: 18,
};

/// The build for this OS. macOS uses the x86_64 build (Rosetta 2 on Apple Silicon).
pub fn pin_for(os: &str, arch: &str) -> Option<Pin> {
    match (os, arch) {
        ("linux", "x86_64") => Some(LINUX_X64),
        ("macos", _) => Some(MACOS),
        ("windows", "x86_64") | ("windows", "aarch64") => Some(WINDOWS_X64),
        _ => None,
    }
}

pub fn pin() -> Option<Pin> {
    pin_for(std::env::consts::OS, std::env::consts::ARCH)
}

/// Where the `phantomjs` command lives (on Linux a small wrapper, see `install`).
pub fn path(dirs: &ToolDirs) -> PathBuf {
    dirs.links.join(exe_name("phantomjs"))
}

fn real_binary(dirs: &ToolDirs) -> PathBuf {
    if cfg!(target_os = "linux") {
        dirs.links.join(format!("phantomjs-{VERSION}.bin"))
    } else {
        path(dirs)
    }
}

pub fn installed(dirs: &ToolDirs) -> bool {
    path(dirs).is_file()
}

/// `PATH` for yt-dlp: Grab's tools folder first, then the inherited entries.
pub fn path_env(tools_dir: &Path, existing: Option<OsString>) -> OsString {
    let mut dirs = vec![tools_dir.to_path_buf()];
    if let Some(p) = existing {
        dirs.extend(std::env::split_paths(&p).filter(|d| d != tools_dir));
    }
    std::env::join_paths(dirs).unwrap_or_else(|_| tools_dir.as_os_str().to_owned())
}

/// Puts Grab's tools folder on the PATH of a yt-dlp command.
pub fn apply_path(cmd: &mut tokio::process::Command, dirs: &ToolDirs) {
    cmd.env("PATH", path_env(&dirs.links, std::env::var_os("PATH")));
}

/// The friendly error for "PhantomJS not found", with the size for this OS.
pub fn missing_error() -> ErrorInfo {
    let size = pin().map(|p| p.size_mb).unwrap_or(20);
    ErrorInfo::new(format!(
        "Grab needs PhantomJS (about {size} MB) to open links from this site. It's installed once into Grab's own folder."
    ))
    .with_hint(Hint::InstallPhantomjs)
}

pub async fn version(dirs: &ToolDirs) -> Option<String> {
    if !installed(dirs) {
        return None;
    }
    crate::process::output_of(&path(dirs), &["--version"]).await
}

/// Apple Silicon Macs need Rosetta 2 for the x86_64 build.
async fn ensure_rosetta() -> AppResult<()> {
    if !(cfg!(target_os = "macos") && std::env::consts::ARCH == "aarch64") {
        return Ok(());
    }
    let ok = crate::process::output_of(Path::new("/usr/bin/arch"), &["-x86_64", "/usr/bin/true"])
        .await
        .is_some();
    if ok {
        Ok(())
    } else {
        Err(ErrorInfo::new(
            "PhantomJS needs Rosetta 2 on Apple Silicon. Install it with “softwareupdate --install-rosetta” in Terminal, then try again.",
        ))
    }
}

pub async fn install(
    dirs: &ToolDirs,
    emit: &(dyn Fn(ToolProgress) + Send + Sync),
) -> AppResult<PathBuf> {
    let pin =
        pin().ok_or_else(|| ErrorInfo::new("PhantomJS isn't available for this platform."))?;
    ensure_rosetta().await?;
    emit(ToolProgress {
        tool: ToolKind::Phantomjs,
        stage: Stage::Checking,
        downloaded: 0,
        total: None,
    });

    std::fs::create_dir_all(&dirs.links)?;
    let archive = dirs.links.join(format!("{}.download", pin.file));
    let mut last_err = ErrorInfo::new("Couldn't download PhantomJS.").with_hint(Hint::Retry);
    let mut ok = false;
    for url in pin.urls {
        match tools::download_verified(url, &archive, pin.sha256, ToolKind::Phantomjs, emit).await {
            Ok(()) => {
                ok = true;
                break;
            }
            Err(e) => last_err = e,
        }
    }
    if !ok {
        let _ = std::fs::remove_file(&archive);
        return Err(last_err);
    }

    emit(ToolProgress {
        tool: ToolKind::Phantomjs,
        stage: Stage::Extracting,
        downloaded: 0,
        total: None,
    });
    let arc = archive.clone();
    let inner = pin.inner;
    let bytes = tokio::task::spawn_blocking(move || extract(&arc, inner))
        .await
        .map_err(|e| ErrorInfo::new(format!("Extraction failed: {e}")))?;
    let _ = std::fs::remove_file(&archive);
    let bytes = bytes?;

    let target = real_binary(dirs);
    tools::write_executable(&target, &bytes)?;
    if cfg!(target_os = "linux") {
        // PhantomJS 2.1.1 can't read modern OpenSSL configuration files and exits with
        // "Auto configuration failed"; this wrapper starts it without one.
        let script = format!(
            "#!/bin/sh\nOPENSSL_CONF=/dev/null exec \"{}\" \"$@\"\n",
            target.display()
        );
        tools::write_executable(&path(dirs), script.as_bytes())?;
    }
    emit(ToolProgress {
        tool: ToolKind::Phantomjs,
        stage: Stage::Done,
        downloaded: 0,
        total: None,
    });
    Ok(path(dirs))
}

pub fn remove(dirs: &ToolDirs) -> AppResult<()> {
    for p in [path(dirs), real_binary(dirs)] {
        match std::fs::remove_file(&p) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

/// Reads one file out of a `.zip` or `.tar.bz2` archive.
pub fn extract(archive: &Path, inner: &str) -> AppResult<Vec<u8>> {
    let corrupt = |e: &dyn std::fmt::Display| ErrorInfo::new(format!("Corrupt archive: {e}"));
    let mut buf = Vec::new();
    if archive.to_string_lossy().contains(".zip") {
        let mut zip =
            zip::ZipArchive::new(std::fs::File::open(archive)?).map_err(|e| corrupt(&e))?;
        let mut entry = zip.by_name(inner).map_err(|e| corrupt(&e))?;
        entry.read_to_end(&mut buf)?;
        return Ok(buf);
    }
    let bz = bzip2::read::BzDecoder::new(std::fs::File::open(archive)?);
    let mut tar = tar::Archive::new(bz);
    for entry in tar.entries()? {
        let mut entry = entry?;
        if entry.path()?.to_string_lossy() == inner {
            entry.read_to_end(&mut buf)?;
            return Ok(buf);
        }
    }
    Err(ErrorInfo::new(
        "PhantomJS wasn't found inside the downloaded archive.",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_match_official_checksums() {
        let linux = pin_for("linux", "x86_64").unwrap();
        assert_eq!(
            linux.sha256,
            "86dd9a4bf4aee45f1a84c9f61cf1947c1d6dce9b9e8d2a907105da7852460d2f"
        );
        assert!(linux.urls[0].starts_with("https://bitbucket.org/ariya/phantomjs/downloads/"));
        // Apple Silicon uses the x86_64 build through Rosetta.
        assert_eq!(pin_for("macos", "aarch64"), pin_for("macos", "x86_64"));
        assert!(pin_for("windows", "x86_64")
            .unwrap()
            .inner
            .ends_with("phantomjs.exe"));
        assert_eq!(pin_for("linux", "aarch64"), None);
        for p in [LINUX_X64, MACOS, WINDOWS_X64] {
            assert_eq!(p.sha256.len(), 64);
            assert!(p.urls.iter().all(|u| u.ends_with(p.file)));
        }
    }

    #[test]
    fn tools_dir_goes_first_on_path() {
        let tools = PathBuf::from(if cfg!(windows) {
            r"C:\grab\tools"
        } else {
            "/data/grab/tools"
        });
        let existing = std::env::join_paths([
            PathBuf::from("/usr/bin"),
            tools.clone(),
            PathBuf::from("/bin"),
        ])
        .unwrap();
        let joined = path_env(&tools, Some(existing));
        let parts: Vec<PathBuf> = std::env::split_paths(&joined).collect();
        assert_eq!(
            parts,
            vec![
                tools.clone(),
                PathBuf::from("/usr/bin"),
                PathBuf::from("/bin")
            ]
        );
        let alone: Vec<PathBuf> = std::env::split_paths(&path_env(&tools, None)).collect();
        assert_eq!(alone, vec![tools]);
    }

    #[test]
    fn missing_error_offers_install() {
        let e = missing_error();
        assert_eq!(e.hint, Some(Hint::InstallPhantomjs));
        assert!(e.message.contains("PhantomJS"));
        assert!(e.message.contains("MB"));
    }

    #[test]
    fn extracts_from_tar_bz2_and_zip() {
        let dir = std::env::temp_dir().join(format!("grab-pjs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tbz = dir.join("p.tar.bz2");
        {
            let enc = bzip2::write::BzEncoder::new(
                std::fs::File::create(&tbz).unwrap(),
                bzip2::Compression::fast(),
            );
            let mut b = tar::Builder::new(enc);
            for (name, body) in [("p/bin/phantomjs", b"pj" as &[u8]), ("p/README", b"no")] {
                let mut h = tar::Header::new_gnu();
                h.set_size(body.len() as u64);
                h.set_mode(0o755);
                h.set_cksum();
                b.append_data(&mut h, name, body).unwrap();
            }
            b.into_inner().unwrap().finish().unwrap();
        }
        assert_eq!(extract(&tbz, "p/bin/phantomjs").unwrap(), b"pj");
        assert!(extract(&tbz, "p/bin/missing").is_err());

        let zp = dir.join("p.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&zp).unwrap());
            z.start_file(
                "p/bin/phantomjs.exe",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            std::io::Write::write_all(&mut z, b"exe").unwrap();
            z.finish().unwrap();
        }
        assert_eq!(extract(&zp, "p/bin/phantomjs.exe").unwrap(), b"exe");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Installs the real PhantomJS (network) and runs it. `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn network_install_phantomjs() {
        let base = std::env::temp_dir().join(format!("grab-pjs-net-{}", std::process::id()));
        let dirs = ToolDirs {
            bin: base.join("bin"),
            links: base.join("tools"),
        };
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let p = rt
            .block_on(install(&dirs, &|p| eprintln!("{p:?}")))
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert!(p.exists());
        let v = rt.block_on(version(&dirs));
        eprintln!("phantomjs --version → {v:?}");
        assert_eq!(v.as_deref(), Some(VERSION));
        remove(&dirs).unwrap();
        assert!(!installed(&dirs));
        let _ = std::fs::remove_dir_all(base);
    }
}
