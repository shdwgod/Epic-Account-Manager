//! Startup and manual checks. Downloads require a separate request. The renderer never supplies a URL, a filename or a checksum.
use crate::error::{Error, Result};
use crate::platform::Platform;
use crate::winhttp::get;
use semver::Version;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const REPO: &str = "/shdwgod/Epic-Account-Manager/releases";
const ZIP: &str = "Portable_Epic-Account-Manager.zip";
const SETUP: &str = "Epic-Account-Manager_Setup.exe";
const SUMS: &str = "SHA256SUMS.txt";
const TTL: Duration = Duration::from_secs(300);
const MAX_PACKAGE: usize = 64 * 1024 * 1024;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    published_at: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
    size: usize,
    digest: Option<String>,
}

fn invalid() -> Error {
    Error::app("update_invalid", "GitHub did not return a valid stable release.")
}

fn unverified() -> Error {
    Error::app(
        "update_unverified",
        "The package, architecture or SHA-256 checksum could not be verified.",
    )
}

fn storage() -> Error {
    Error::app(
        "update_storage",
        "Cannot save the update. Check free space and existing files in Updates.",
    )
}

impl Asset {
    fn hash(&self) -> Option<&str> {
        self.digest
            .as_deref()?
            .strip_prefix("sha256:")
            .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
    }

    fn verify(&self, bytes: &[u8]) -> Result<()> {
        if self.size != bytes.len() || self.hash() != Some(crate::crypto::hex(&Sha256::digest(bytes)).as_str()) {
            return Err(unverified());
        }
        Ok(())
    }
}

struct Checked {
    version: Version,
    date: String,
    newer: bool,
    package: Option<Asset>,
    sums: Option<Asset>,
}

impl Checked {
    fn parse(data: &[u8], current: &str, portable: bool) -> Result<Self> {
        let mut release: Release = serde_json::from_slice(data).map_err(|_| invalid())?;
        let tag = release.tag_name.strip_prefix('v').ok_or_else(invalid)?;
        let version = Version::parse(tag).map_err(|_| invalid())?;
        if release.draft || release.prerelease || !version.pre.is_empty() || !version.build.is_empty() {
            return Err(invalid());
        }
        let date = chrono::DateTime::parse_from_rfc3339(&release.published_at).map_err(|_| invalid())?;
        let current = Version::parse(current).map_err(|_| invalid())?;
        let mut take = |name: &str, limit: usize| {
            let assets = &mut release.assets;
            if assets.iter().filter(|a| a.name == name).count() != 1 {
                return None;
            }
            let index = assets.iter().position(|a| a.name == name)?;
            let asset = assets.swap_remove(index);
            (asset.state == "uploaded" && (1..=limit).contains(&asset.size) && asset.hash().is_some())
                .then_some(asset)
        };
        Ok(Self {
            newer: version.cmp_precedence(&current).is_gt(),
            version,
            date: date.to_rfc3339(),
            package: take(if portable { ZIP } else { SETUP }, MAX_PACKAGE),
            sums: take(SUMS, 16384),
        })
    }

    fn page(&self) -> String {
        format!("https://github.com{REPO}/tag/v{}", self.version)
    }

    fn info(&self) -> Value {
        let supported = cfg!(target_arch = "x86_64") && self.sums.is_some();
        let package = self.package.as_ref().filter(|_| supported);
        json!({
            "version": self.version.to_string(), "publishedAt": self.date, "newer": self.newer,
            "page": self.page(), "asset": package.map(|a| &a.name), "sha256": package.and_then(Asset::hash)
        })
    }

    fn folder(&self, data: &Path) -> PathBuf {
        data.join("Updates").join(format!("v{}", self.version))
    }

    fn download(&self, data: &Path, fetch: impl Fn(&str, usize) -> Result<Vec<u8>>) -> Result<()> {
        if !self.newer || !cfg!(target_arch = "x86_64") {
            return Err(unverified());
        }
        let sums = self.sums.as_ref().ok_or_else(unverified)?;
        let package = self.package.as_ref().ok_or_else(unverified)?;
        let read = |asset: &Asset| {
            let path = format!("{REPO}/download/v{}/{}", self.version, asset.name);
            let bytes = fetch(&path, asset.size)?;
            asset.verify(&bytes)?;
            Ok::<_, Error>(bytes)
        };
        let manifest = read(sums)?;
        let text = std::str::from_utf8(&manifest).map_err(|_| unverified())?;
        let target = format!("# Epic Account Manager v{} windows-x86_64", self.version);
        let checksum = format!("{}  {}", package.hash().ok_or_else(unverified)?, package.name);
        if text.lines().next() != Some(target.as_str()) || !text.lines().any(|line| line == checksum) {
            return Err(unverified());
        }
        let bytes = read(package)?;
        let dir = self.folder(data);
        fs::create_dir_all(&dir).map_err(|_| storage())?;
        let dest = dir.join(&package.name);
        if dest.exists() {
            if fs::metadata(&dest).map_err(|_| storage())?.len() != package.size as u64 {
                return Err(storage());
            }
            return package.verify(&fs::read(dest).map_err(|_| storage())?);
        }
        let mut file = tempfile::NamedTempFile::new_in(&dir).map_err(|_| storage())?;
        file.write_all(&bytes)
            .and_then(|_| file.as_file().sync_all())
            .map_err(|_| storage())?;
        // Keep Windows' Internet zone warning. On volumes without alternate streams use the release page.
        let mut zone = file.path().as_os_str().to_owned();
        zone.push(":Zone.Identifier");
        fs::write(zone, b"[ZoneTransfer]\r\nZoneId=3\r\n").map_err(|_| storage())?;
        file.persist_noclobber(dest).map_err(|_| storage())?;
        Ok(())
    }
}

#[derive(Default)]
pub struct Checker(Mutex<Option<(Instant, Checked)>>);

impl Checker {
    pub fn call(&self, command: &str, arg: &Value, platform: &dyn Platform) -> Result<Value> {
        let mut cache = self
            .0
            .try_lock()
            .map_err(|_| Error::app("update_busy", "An update request is in progress."))?;
        if command == "checkUpdate" {
            if let Some((at, release)) = cache.as_ref() {
                if at.elapsed() < TTL {
                    return Ok(release.info());
                }
            }
            *cache = None;
            let response = get("api.github.com", &format!("/repos{REPO}/latest"), 1024 * 1024)?;
            let release = Checked::parse(&response, env!("CARGO_PKG_VERSION"), cfg!(feature = "portable"))?;
            let info = release.info();
            *cache = Some((Instant::now(), release));
            return Ok(info);
        }
        let (at, release) = cache.as_ref().ok_or_else(invalid)?;
        if arg["version"] != release.version.to_string() {
            return Err(invalid());
        }
        match command {
            "openRelease" => platform
                .open_uri(&release.page())
                .map_err(|_| Error::app("update_open", "Could not open the release page."))?,
            "downloadUpdate" => {
                if at.elapsed() > Duration::from_secs(3600) {
                    return Err(Error::app(
                        "update_expired",
                        "Check for updates again before downloading.",
                    ));
                }
                release.download(&platform.data_dir(), |path, limit| get("github.com", path, limit))?;
            }
            "openUpdateFolder" => platform
                .open_folder(&release.folder(&platform.data_dir()))
                .map_err(|_| storage())?,
            _ => return Err(invalid()),
        }
        Ok(json!(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::hex;

    const BODY: &[u8] = b"sample package";
    const TARGET: &str = "# Epic Account Manager v2.3.10 windows-x86_64";

    fn asset(name: &str, data: &[u8]) -> Value {
        json!({"name": name, "state": "uploaded", "size": data.len(),
            "digest": format!("sha256:{}", hex(&Sha256::digest(data))),
            "browser_download_url": "https://example.invalid/untrusted"})
    }

    fn fixture(target: &str) -> (Value, String) {
        let hash = hex(&Sha256::digest(BODY));
        let sums = format!("{target}\r\n{hash}  {ZIP}\r\n{hash}  {SETUP}\r\n");
        (
            json!({
                "tag_name":"v2.3.10", "published_at":"2026-12-10T12:00:00Z",
                "draft":false, "prerelease":false, "html_url":"https://example.invalid",
                "assets":[asset(ZIP, BODY), asset(SETUP, BODY), asset(SUMS, sums.as_bytes())]
            }),
            sums,
        )
    }

    fn parse(value: &Value, portable: bool) -> Checked {
        Checked::parse(value.to_string().as_bytes(), "2.3.5", portable).unwrap()
    }

    #[test]
    fn only_a_newer_stable_release_can_be_downloaded() {
        let (mut value, _) = fixture(TARGET);
        let release = parse(&value, true);
        assert!(release.newer);
        assert_eq!(
            release.page(),
            "https://github.com/shdwgod/Epic-Account-Manager/releases/tag/v2.3.10"
        );
        assert_eq!(release.package.unwrap().name, ZIP);
        assert_eq!(parse(&value, false).package.unwrap().name, SETUP);
        for current in ["2.3.10", "3.0.0"] {
            let release = Checked::parse(value.to_string().as_bytes(), current, false).unwrap();
            assert!(!release.newer);
            assert!(release
                .download(Path::new("."), |_, _| panic!("should not download"))
                .is_err());
        }
        for tag in ["v2.3.11-beta.1", "v2.03.1", "v2.3.11/extra", "latest", "v2.3.11+other"] {
            value["tag_name"] = json!(tag);
            assert!(Checked::parse(value.to_string().as_bytes(), "2.3.5", false).is_err());
        }
        for key in ["draft", "prerelease", "published_at"] {
            let (mut invalid, _) = fixture(TARGET);
            invalid[key] = json!(true);
            assert!(Checked::parse(invalid.to_string().as_bytes(), "2.3.5", false).is_err());
        }
    }

    #[test]
    fn incomplete_or_ambiguous_assets_never_fall_back_to_the_other_variant() {
        let (mut value, _) = fixture(TARGET);
        value["assets"].as_array_mut().unwrap().push(asset(ZIP, BODY));
        assert!(parse(&value, true).package.is_none());
        for key in ["digest", "size", "state"] {
            let (mut value, _) = fixture(TARGET);
            value["assets"][0][key] = match key {
                "size" => json!(MAX_PACKAGE + 1),
                _ => json!("invalid"),
            };
            assert!(parse(&value, true).package.is_none());
        }
    }

    #[test]
    fn wrong_target_or_corrupt_bytes_leave_no_package() {
        let dir = tempfile::tempdir().unwrap();
        for target in [
            TARGET,
            "# Epic Account Manager v2.3.10 windows-arm64",
            "# Epic Account Manager v2.3.9 windows-x86_64",
        ] {
            let (value, sums) = fixture(target);
            let release = parse(&value, true);
            let result = release.download(dir.path(), |path, _| {
                if path.ends_with(SUMS) {
                    return Ok(sums.as_bytes().to_vec());
                }
                assert_eq!(target, TARGET);
                Ok(vec![0; BODY.len()])
            });
            assert_eq!(result.unwrap_err().code(), "update_unverified");
            assert!(!release.folder(dir.path()).exists());
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn verified_download_preserves_existing_files_and_carries_internet_zone() {
        for portable in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let (value, sums) = fixture(TARGET);
            let release = parse(&value, portable);
            let name = if portable { ZIP } else { SETUP };
            let fetch = |path: &str, _: usize| {
                assert!(path.starts_with("/shdwgod/Epic-Account-Manager/releases/download/v2.3.10/"));
                if path.ends_with(SUMS) {
                    return Ok(sums.as_bytes().to_vec());
                }
                assert!(path.ends_with(name));
                Ok(BODY.to_vec())
            };
            release.download(dir.path(), fetch).unwrap();
            let saved = release.folder(dir.path()).join(name);
            assert_eq!(fs::read(&saved).unwrap(), BODY);
            assert!(
                fs::read_to_string(saved.with_file_name(format!("{name}:Zone.Identifier")))
                    .unwrap()
                    .contains("ZoneId=3")
            );
            fs::write(&saved, b"existing").unwrap();
            assert!(release.download(dir.path(), fetch).is_err());
            assert_eq!(fs::read(saved).unwrap(), b"existing");
        }
    }

    #[test]
    #[ignore = "requires completed package.ps1 output in dist"]
    fn packaged_release_is_accepted() {
        let version = env!("CARGO_PKG_VERSION");
        let read = |name: &str| fs::read(Path::new("dist").join(name)).unwrap();
        let assets: Vec<Value> = [SETUP, ZIP, SUMS].iter().map(|name| asset(name, &read(name))).collect();
        let (mut value, _) = fixture(TARGET);
        value["tag_name"] = json!(format!("v{version}"));
        value["assets"] = json!(assets);
        for portable in [true, false] {
            let release = Checked::parse(value.to_string().as_bytes(), "0.0.0", portable).unwrap();
            let dir = tempfile::tempdir().unwrap();
            let name = if portable { ZIP } else { SETUP };
            release
                .download(dir.path(), |path, _| {
                    let file = path.rsplit('/').next().unwrap();
                    assert!(file == name || file == SUMS);
                    Ok(read(file))
                })
                .unwrap();
            assert_eq!(fs::read(release.folder(dir.path()).join(name)).unwrap(), read(name));
        }
    }

    #[test]
    fn cached_checks_are_bound_to_the_displayed_version() {
        let root = tempfile::tempdir().unwrap();
        let platform = crate::winplat::WinPlatform::portable(&root.path().join("mock.exe")).unwrap();
        let (value, _) = fixture(TARGET);
        let release = parse(&value, true);
        let expected = release.info();
        let checker = Checker(Mutex::new(Some((Instant::now(), release))));
        assert_eq!(checker.call("checkUpdate", &Value::Null, &platform).unwrap(), expected);
        let wrong = json!({"version":"2.3.11"});
        assert_eq!(
            checker.call("downloadUpdate", &wrong, &platform).unwrap_err().code(),
            "update_invalid"
        );
        let mut locked = checker.0.lock().unwrap();
        assert_eq!(
            checker.call("checkUpdate", &Value::Null, &platform).unwrap_err().code(),
            "update_busy"
        );
        locked.as_mut().unwrap().0 -= Duration::from_secs(3601);
        drop(locked);
        assert_eq!(
            checker.call("downloadUpdate", &expected, &platform).unwrap_err().code(),
            "update_expired"
        );
    }

    #[test]
    #[ignore = "explicit public GitHub connectivity test, never executes downloaded bytes"]
    fn public_github_transport() {
        let response = get("api.github.com", &format!("/repos{REPO}/latest"), 1024 * 1024).unwrap();
        for portable in [false, true] {
            let release = Checked::parse(&response, "0.0.0", portable).unwrap();
            let asset = release.package.unwrap();
            let bytes = get(
                "github.com",
                &format!("{REPO}/download/v{}/{}", release.version, asset.name),
                asset.size,
            )
            .unwrap();
            asset.verify(&bytes).unwrap();
            println!("Verified v{} {}", release.version, asset.name);
        }
    }
}
