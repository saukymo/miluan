//! Application releases are independent of the optional game data refresh.
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::{digest, signature};
use semver::Version;
use serde::Deserialize;
use std::{env, fs, path::Path, process::Command};

const RELEASES: &str = "https://github.com/saukymo/miluan/releases";
const PUBLIC_KEY: &[u8; 32] = include_bytes!("../data/update-public.keybin");
const MAX_FILE: u64 = 128 * 1024 * 1024;
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize)]
struct Envelope {
    payload: String,
    signature: String,
}

#[derive(Deserialize)]
pub struct Manifest {
    application: String,
    pub version: String,
    windows: Asset,
    macos: Asset,
}

impl Manifest {
    fn is_newer_than(&self, current: &str) -> Result<bool> {
        Ok(Version::parse(&self.version)? > Version::parse(current)?)
    }
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    sha256: String,
}

fn verify_manifest(bytes: &[u8], public_key: &[u8]) -> Result<Manifest> {
    let signed: Envelope = serde_json::from_slice(bytes)?;
    signature::UnparsedPublicKey::new(&signature::ED25519, public_key)
        .verify(
            signed.payload.as_bytes(),
            &STANDARD.decode(signed.signature)?,
        )
        .map_err(|_| anyhow::anyhow!("更新签名无效"))?;
    let manifest: Manifest = serde_json::from_str(&signed.payload)?;
    ensure!(manifest.application == "saukymo/miluan", "应用不匹配");
    ensure!(
        manifest.windows.name == "Miluan.exe" && manifest.macos.name == "Miluan-macOS-arm64.zip",
        "安装包不匹配"
    );
    for asset in [&manifest.windows, &manifest.macos] {
        ensure!((1..MAX_FILE).contains(&asset.size), "安装包大小异常");
    }
    let v = Version::parse(&manifest.version)?;
    ensure!(v.pre.is_empty() && v.build.is_empty(), "只接受稳定版本");
    Ok(manifest)
}

impl Asset {
    fn verify(&self, bytes: &[u8]) -> Result<()> {
        ensure!(bytes.len() as u64 == self.size, "安装包不完整");
        let hash = digest::digest(&digest::SHA256, bytes);
        let actual: String = hash.as_ref().iter().map(|b| format!("{b:02x}")).collect();
        ensure!(actual == self.sha256, "安装包校验失败");
        Ok(())
    }
}

#[cfg(any(windows, test))]
fn https_proxy(settings: &str) -> Option<&str> {
    let settings = settings.trim();
    let proxy = if settings.contains('=') {
        settings.split(';').find_map(|entry| {
            let (scheme, proxy) = entry.split_once('=')?;
            scheme
                .trim()
                .eq_ignore_ascii_case("https")
                .then_some(proxy.trim())
        })?
    } else {
        settings
    };
    (!proxy.is_empty()).then_some(proxy)
}

#[cfg(windows)]
fn system_proxy() -> Option<String> {
    if env::var_os("HTTPS_PROXY").is_some() || env::var_os("ALL_PROXY").is_some() {
        return None;
    }
    let settings = windows_registry::CURRENT_USER
        .open(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings")
        .ok()?;
    if settings.get_u32("ProxyEnable").ok()? != 1 {
        return None;
    }
    let server = settings.get_string("ProxyServer").ok()?;
    https_proxy(&server).map(str::to_owned)
}

fn fetch(path: &str, limit: u64, seconds: &str) -> Result<Vec<u8>> {
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let root = env::var_os("SystemRoot").context("缺少 Windows 系统目录")?;
        let mut cmd = Command::new(Path::new(&root).join("System32/curl.exe"));
        cmd.creation_flags(0x08000000);
        if let Some(proxy) = system_proxy() {
            cmd.env("HTTPS_PROXY", proxy);
        }
        cmd
    };
    #[cfg(not(windows))]
    let mut cmd = Command::new("/usr/bin/curl");
    let out = cmd
        .args([
            "-q",
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-redirs",
            "5",
            "--connect-timeout",
            "12",
            "--speed-limit",
            "1024",
            "--speed-time",
            "45",
            "--max-time",
            seconds,
            "--max-filesize",
            &limit.to_string(),
        ])
        .arg(format!("{RELEASES}/{path}"))
        .output()?;
    ensure!(
        out.status.code() != Some(28),
        "连接 GitHub 超时，请稍后重试"
    );
    ensure!(
        out.status.success() && out.stdout.len() as u64 <= limit,
        "无法下载 GitHub 发布文件"
    );
    Ok(out.stdout)
}

fn latest() -> Result<Manifest> {
    let data = fetch("latest/download/update.json", 16 * 1024, "40")?;
    verify_manifest(&data, PUBLIC_KEY)
}

pub fn check_only() -> Result<String> {
    Ok(latest()?.version)
}

fn check_binary(exe: &Path, home: &Path) -> Result<()> {
    let mut cmd = Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let status = cmd.env("MILUAN_HOME", home).arg("--check-data").status()?;
    ensure!(status.success(), "新版内置资源校验失败");
    Ok(())
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn install(exe: &Path, bytes: &[u8], version: &str) -> Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let bundle = exe.ancestors().nth(3).context("未找到应用包")?;
    ensure!(
        bundle.extension().is_some_and(|s| s == "app") && exe.ends_with("Contents/MacOS/miluan"),
        "请从已安装的应用启动"
    );
    let parent = bundle.parent().context("未找到应用目录")?;
    let stage = tempfile::Builder::new()
        .prefix(".miluan-")
        .tempdir_in(parent)?;
    let archive = stage.path().join("release.zip");
    fs::write(&archive, bytes)?;
    let status = Command::new("/usr/bin/ditto")
        .args(["-x", "-k"])
        .arg(&archive)
        .arg(stage.path())
        .status()?;
    ensure!(status.success(), "无法解压新版应用");
    let next = stage.path().join("奇境手册.app");
    ensure!(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(&next)
            .status()?
            .success(),
        "应用签名校验失败"
    );
    for (field, expected) in [
        ("CFBundleIdentifier", "com.mkdef.miluan"),
        ("CFBundleShortVersionString", version),
    ] {
        let out = Command::new("/usr/bin/plutil")
            .args(["-extract", field, "raw"])
            .arg(next.join("Contents/Info.plist"))
            .output()?;
        ensure!(
            out.status.success() && std::str::from_utf8(&out.stdout)?.trim() == expected,
            "应用版本或标识不匹配"
        );
    }
    check_binary(
        &next.join("Contents/MacOS/miluan"),
        &stage.path().join("check"),
    )?;
    let old = CString::new(bundle.as_os_str().as_bytes())?;
    let new = CString::new(next.as_os_str().as_bytes())?;
    // SAFETY: both paths are live, nul-terminated strings on the same volume.
    // A failed swap leaves the installed bundle intact.
    if unsafe { libc::renamex_np(old.as_ptr(), new.as_ptr(), libc::RENAME_SWAP) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn install(_: &Path, bytes: &[u8], _: &str) -> Result<()> {
    let stage = tempfile::tempdir()?;
    let next = stage.path().join("Miluan.exe");
    fs::write(&next, bytes)?;
    check_binary(&next, &stage.path().join("check"))?;
    self_replace::self_replace(next)?;
    Ok(())
}

pub fn supported() -> bool {
    let Ok(exe) = env::current_exe() else {
        return false;
    };
    if cfg!(debug_assertions) || exe.parent().is_some_and(|p| p.ends_with("target/release")) {
        return false;
    }
    (cfg!(all(target_os = "macos", target_arch = "aarch64"))
        && exe.ends_with("Contents/MacOS/miluan"))
        || cfg!(all(windows, target_arch = "x86_64"))
}

pub fn available() -> Result<Option<Manifest>> {
    let manifest = latest()?;
    Ok(manifest.is_newer_than(VERSION)?.then_some(manifest))
}

pub fn install_update(manifest: Manifest) -> Result<String> {
    ensure!(supported(), "当前构建不支持自动更新");
    let exe = env::current_exe()?;
    let asset = if cfg!(windows) {
        &manifest.windows
    } else {
        &manifest.macos
    };
    let path = format!("download/v{}/{}", manifest.version, asset.name);
    let bytes = fetch(&path, asset.size, "600")?;
    asset.verify(&bytes)?;
    #[cfg(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(windows, target_arch = "x86_64")
    ))]
    install(&exe, &bytes, &manifest.version)?;
    Ok(manifest.version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::{
        rand::SystemRandom,
        signature::{Ed25519KeyPair, KeyPair},
    };
    use serde_json::json;

    fn signed(version: &str) -> (Vec<u8>, Vec<u8>) {
        let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let payload = json!({
            "application": "saukymo/miluan", "version": version,
            "windows": { "name": "Miluan.exe", "size": 3, "sha256": hash },
            "macos": { "name": "Miluan-macOS-arm64.zip", "size": 3, "sha256": hash }
        })
        .to_string();
        let secret = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
        let pair = Ed25519KeyPair::from_pkcs8(secret.as_ref()).unwrap();
        let signature = STANDARD.encode(pair.sign(payload.as_bytes()).as_ref());
        let envelope = json!({ "payload": payload, "signature": signature });
        (
            serde_json::to_vec(&envelope).unwrap(),
            pair.public_key().as_ref().to_vec(),
        )
    }

    #[test]
    fn reads_only_the_proxy_for_https_downloads() {
        assert_eq!(
            https_proxy(" proxy.example:8800 "),
            Some("proxy.example:8800")
        );
        assert_eq!(https_proxy("http=one;HTTPS=two;socks=three"), Some("two"));
        assert_eq!(https_proxy("http=one"), None);
        assert_eq!(https_proxy("https= "), None);
    }

    #[test]
    fn accepts_only_newer_stable_releases() {
        let (bytes, key) = signed("0.10.0");
        let release = verify_manifest(&bytes, &key).unwrap();
        assert!(release.is_newer_than("0.9.9").unwrap());
        assert!(!release.is_newer_than("0.10.0").unwrap());
        assert!(!release.is_newer_than("1.0.0").unwrap());
        for version in ["0.11.0-rc.1", "0.11.0+dev", "../0.11.0"] {
            let (bytes, key) = signed(version);
            assert!(verify_manifest(&bytes, &key).is_err());
        }
    }

    #[test]
    fn rejects_unknown_keys_and_modified_versions() {
        let (bytes, key) = signed("1.0.0");
        assert!(verify_manifest(&bytes, PUBLIC_KEY).is_err());
        let modified = String::from_utf8(bytes).unwrap().replace("1.0.0", "9.0.0");
        assert!(verify_manifest(modified.as_bytes(), &key).is_err());
    }

    #[test]
    fn validates_download_size_and_hash() {
        let (bytes, key) = signed("1.0.0");
        let asset = verify_manifest(&bytes, &key).unwrap().windows;
        asset.verify(b"abc").unwrap();
        assert!(asset.verify(b"ab").is_err());
        assert!(asset.verify(b"bad").is_err());
    }
}
