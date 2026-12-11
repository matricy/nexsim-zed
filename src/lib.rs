use std::fs;

use zed_extension_api::{self as zed, LanguageServerId, Result, settings::LspSettings};

const RELEASES_REPO: &str = "matricy/nexsim-releases";
const BINARY_NAME: &str = "nex-lsp";

struct NexsimExtension {
    cached_binary_path: Option<String>,
}

struct ResolvedBinary {
    path: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
}

impl NexsimExtension {
    fn resolve_binary(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<ResolvedBinary> {
        let binary_settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|settings| settings.binary);

        let args = binary_settings
            .as_ref()
            .and_then(|b| b.arguments.clone())
            .unwrap_or_default();
        let env = binary_settings
            .as_ref()
            .and_then(|b| b.env.clone())
            .map(|map| map.into_iter().collect())
            .unwrap_or_default();

        // 1. Explicit binary path configured in Zed settings.json.
        if let Some(path) = binary_settings.and_then(|b| b.path) {
            return Ok(ResolvedBinary { path, args, env });
        }

        // 2. Installed on PATH.
        if let Some(path) = worktree.which(BINARY_NAME) {
            return Ok(ResolvedBinary { path, args, env });
        }

        // 3. Previously downloaded binary in the extension workdir.
        if let Some(path) = &self.cached_binary_path
            && fs::metadata(path).is_ok_and(|stat| stat.is_file())
        {
            return Ok(ResolvedBinary {
                path: path.clone(),
                args,
                env,
            });
        }

        // 4. Download the latest prebuilt binary from matricy/nexsim-releases.
        let path = self.download_latest_binary(language_server_id)?;
        self.cached_binary_path = Some(path.clone());
        Ok(ResolvedBinary { path, args, env })
    }

    fn download_latest_binary(&self, language_server_id: &LanguageServerId) -> Result<String> {
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let (platform, arch) = zed::current_platform();
        let asset_name = release_asset_name(platform, arch)?;

        let release = zed::latest_github_release(
            RELEASES_REPO,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;

        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == asset_name)
            .ok_or_else(|| {
                format!(
                    "no `{asset_name}` asset found in {RELEASES_REPO} release {}",
                    release.version
                )
            })?;

        let version_dir = format!("{BINARY_NAME}-{}", release.version);
        let binary_path = match platform {
            zed::Os::Windows => format!("{version_dir}/{BINARY_NAME}.exe"),
            _ => format!("{version_dir}/{BINARY_NAME}"),
        };

        if !fs::metadata(&binary_path).is_ok_and(|stat| stat.is_file()) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            fs::create_dir_all(&version_dir)
                .map_err(|err| format!("failed to create directory `{version_dir}`: {err}"))?;

            zed::download_file(
                &asset.download_url,
                &binary_path,
                zed::DownloadedFileType::Uncompressed,
            )
            .map_err(|err| format!("failed to download `{asset_name}`: {err}"))?;

            zed::make_file_executable(&binary_path)?;

            cleanup_old_versions(&version_dir);
        }

        Ok(binary_path)
    }
}

fn release_asset_name(platform: zed::Os, arch: zed::Architecture) -> Result<&'static str> {
    match (platform, arch) {
        (zed::Os::Mac, zed::Architecture::Aarch64) => Ok("nex-lsp-darwin-arm64"),
        (zed::Os::Mac, zed::Architecture::X8664) => Ok("nex-lsp-darwin-x64"),
        (zed::Os::Linux, zed::Architecture::X8664) => Ok("nex-lsp-linux-x64"),
        (zed::Os::Windows, zed::Architecture::X8664) => Ok("nex-lsp-windows-x64.exe"),
        _ => Err(format!(
            "no prebuilt nex-lsp binary available for {platform:?}/{arch:?}; install nex-lsp on PATH or configure `lsp.nex-lsp.binary.path` in Zed settings"
        )),
    }
}

fn cleanup_old_versions(current_version_dir: &str) {
    let Ok(entries) = fs::read_dir(".") else {
        return;
    };
    let prefix = format!("{BINARY_NAME}-");
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str.starts_with(&prefix) && name_str != current_version_dir {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

impl zed::Extension for NexsimExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let resolved = self.resolve_binary(language_server_id, worktree)?;
        Ok(zed::Command {
            command: resolved.path,
            args: resolved.args,
            env: resolved.env,
        })
    }
}

zed::register_extension!(NexsimExtension);
