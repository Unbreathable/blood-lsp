use std::fs;
use zed_extension_api::{
    self as zed,
    lsp::{Completion, CompletionKind, Symbol, SymbolKind},
    serde_json,
    settings::LspSettings,
    CodeLabel, CodeLabelSpan, LanguageServerId, Result,
};

const GITHUB_REPO: &str = "conikeec/blood-lsp";
const SERVER_ID: &str = "blood-lsp";

struct ServerCommand {
    command: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
}

struct BloodExtension {
    cached_binary_path: Option<String>,
}

impl BloodExtension {
    fn resolve_server_binary(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<ServerCommand> {
        let lsp_settings = LspSettings::for_worktree(SERVER_ID, worktree).ok();
        let env = lsp_settings
            .as_ref()
            .and_then(|s| s.binary.as_ref())
            .and_then(|b| b.env.clone())
            .map(|m| m.into_iter().collect::<Vec<_>>())
            .unwrap_or_default();

        // 1. Respect explicit user-configured binary path in Zed settings.json
        if let Some(binary) = lsp_settings.as_ref().and_then(|s| s.binary.as_ref()) {
            if let Some(path) = &binary.path {
                let args = binary.arguments.clone().unwrap_or_default();
                return Ok(ServerCommand {
                    command: path.clone(),
                    args,
                    env,
                });
            }
        }

        let extra_args = lsp_settings
            .as_ref()
            .and_then(|s| s.binary.as_ref())
            .and_then(|b| b.arguments.clone())
            .unwrap_or_default();

        let blood_on_path = worktree.which("blood");

        // 2. Prefer `blood-lsp` on PATH (hybrid mode with compiler-backed `blood lsp`)
        if let Some(path) = worktree.which("blood-lsp") {
            let mut args = Vec::new();
            if let Some(blood_bin) = blood_on_path {
                args.push("--blood-bin".to_string());
                args.push(blood_bin);
            }
            args.extend(extra_args);
            return Ok(ServerCommand {
                command: path,
                args,
                env,
            });
        }

        // 3. Cached downloaded release binary from previous Zed session
        if let Some(path) = &self.cached_binary_path {
            if fs::metadata(path).is_ok_and(|m| m.is_file()) {
                let mut args = Vec::new();
                if let Some(blood_bin) = blood_on_path {
                    args.push("--blood-bin".to_string());
                    args.push(blood_bin);
                }
                args.extend(extra_args);
                return Ok(ServerCommand {
                    command: path.clone(),
                    args,
                    env,
                });
            }
        }

        // 4. Try downloading prebuilt `blood-lsp` binary from GitHub Releases
        if let Ok(downloaded) = self.download_release_binary(language_server_id) {
            self.cached_binary_path = Some(downloaded.clone());
            let mut args = Vec::new();
            if let Some(blood_bin) = blood_on_path {
                args.push("--blood-bin".to_string());
                args.push(blood_bin);
            }
            args.extend(extra_args);
            return Ok(ServerCommand {
                command: downloaded,
                args,
                env,
            });
        }

        // 5. Seamless fallback to native `blood lsp` if the Blood compiler is installed
        if let Some(blood_bin) = blood_on_path {
            let mut args = vec!["lsp".to_string()];
            args.extend(extra_args);
            return Ok(ServerCommand {
                command: blood_bin,
                args,
                env,
            });
        }

        Err(
            "Neither `blood-lsp` nor `blood` was found on PATH. Install Blood (`https://blood-lang.org`) \
             or install `blood-lsp` (`cargo install --git https://github.com/conikeec/blood-lsp blood-lsp`)."
                .to_string(),
        )
    }

    fn download_release_binary(&self, language_server_id: &LanguageServerId) -> Result<String> {
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let release = zed::latest_github_release(
            GITHUB_REPO,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;

        let (platform, arch) = zed::current_platform();
        let target = match (platform, arch) {
            (zed::Os::Mac, zed::Architecture::Aarch64) => "aarch64-apple-darwin",
            (zed::Os::Mac, zed::Architecture::X8664) => "x86_64-apple-darwin",
            (zed::Os::Linux, zed::Architecture::X8664) => "x86_64-unknown-linux-gnu",
            (zed::Os::Linux, zed::Architecture::Aarch64) => "aarch64-unknown-linux-gnu",
            (zed::Os::Windows, zed::Architecture::X8664) => "x86_64-pc-windows-msvc",
            _ => return Err(format!("unsupported platform: {platform:?} {arch:?}")),
        };

        let is_windows = matches!(platform, zed::Os::Windows);
        let asset_ext = if is_windows { "zip" } else { "tar.gz" };
        let asset_name = format!("blood-lsp-{target}.{asset_ext}");

        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("release asset `{asset_name}` not found"))?;

        let version_dir = format!("blood-lsp-{}", release.version);
        let bin_name = if is_windows {
            "blood-lsp.exe"
        } else {
            "blood-lsp"
        };
        let binary_path = format!("{version_dir}/{bin_name}");

        if !fs::metadata(&binary_path).is_ok_and(|m| m.is_file()) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            let file_type = if is_windows {
                zed::DownloadedFileType::Zip
            } else {
                zed::DownloadedFileType::GzipTar
            };

            zed::download_file(&asset.download_url, &version_dir, file_type)
                .map_err(|e| format!("failed to download `{asset_name}`: {e}"))?;

            zed::make_file_executable(&binary_path)?;

            // Clean up older cached versions
            if let Ok(entries) = fs::read_dir(".") {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    let name_str = name.to_string_lossy();
                    if name_str.starts_with("blood-lsp-") && name_str != version_dir {
                        let _ = fs::remove_dir_all(entry.path());
                    }
                }
            }
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::None,
        );

        Ok(binary_path)
    }
}

impl zed::Extension for BloodExtension {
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
        let cmd = self.resolve_server_binary(language_server_id, worktree)?;
        Ok(zed::Command {
            command: cmd.command,
            args: cmd.args,
            env: cmd.env,
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let settings = LspSettings::for_worktree(SERVER_ID, worktree)
            .ok()
            .and_then(|s| s.initialization_options);
        Ok(settings)
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let settings = LspSettings::for_worktree(SERVER_ID, worktree)
            .ok()
            .and_then(|s| s.settings);
        Ok(settings)
    }

    fn label_for_completion(
        &self,
        _language_server_id: &LanguageServerId,
        completion: Completion,
    ) -> Option<CodeLabel> {
        let detail = completion.detail.as_deref();
        match completion.kind? {
            CompletionKind::Function | CompletionKind::Method => {
                Some(callable_label(&completion.label, detail))
            }
            CompletionKind::Struct | CompletionKind::Enum | CompletionKind::Interface => {
                let kw = match completion.kind? {
                    CompletionKind::Struct => "struct",
                    CompletionKind::Enum => "enum",
                    _ => "trait",
                };
                Some(type_label(&completion.label, kw))
            }
            CompletionKind::Field => {
                let code = detail
                    .map(ToString::to_string)
                    .unwrap_or_else(|| completion.label.clone());
                let len = completion.label.len().min(code.len());
                Some(CodeLabel {
                    spans: vec![CodeLabelSpan::code_range(0..code.len())],
                    filter_range: (0..len).into(),
                    code,
                })
            }
            _ => None,
        }
    }

    fn label_for_symbol(
        &self,
        _language_server_id: &LanguageServerId,
        symbol: Symbol,
    ) -> Option<CodeLabel> {
        let prefix = match symbol.kind {
            SymbolKind::Function | SymbolKind::Method => "fn ",
            SymbolKind::Struct => "struct ",
            SymbolKind::Enum => "enum ",
            SymbolKind::Interface => "trait ",
            SymbolKind::Constant => "const ",
            SymbolKind::Module => "namespace ",
            _ => return None,
        };
        let code = format!("{prefix}{}", symbol.name);
        Some(CodeLabel {
            spans: vec![CodeLabelSpan::code_range(0..code.len())],
            filter_range: (prefix.len()..code.len()).into(),
            code,
        })
    }
}

fn type_label(name: &str, keyword: &str) -> CodeLabel {
    let code = format!("{keyword} {name}");
    CodeLabel {
        spans: vec![
            CodeLabelSpan::code_range(keyword.len() + 1..code.len()),
            CodeLabelSpan::literal(" ", None),
            CodeLabelSpan::code_range(0..keyword.len()),
        ],
        filter_range: (0..name.len()).into(),
        code,
    }
}

fn callable_label(name: &str, detail: Option<&str>) -> CodeLabel {
    let signature = detail
        .and_then(|detail| {
            let params = detail.find('(')?;
            let head = &detail[..params];
            // Named declarations can carry generic parameters before the argument list.
            let start = head
                .rfind(name)
                .map(|offset| offset + name.len())
                .filter(|&offset| head[offset..].starts_with('<'))
                .unwrap_or(params);
            Some(&detail[start..])
        })
        .unwrap_or("()");
    let code = format!("fn {name}{signature}");
    CodeLabel {
        spans: vec![CodeLabelSpan::code_range("fn ".len()..code.len())],
        filter_range: (0..name.len()).into(),
        code,
    }
}

zed::register_extension!(BloodExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_labels_show_the_name_before_the_kind() {
        for (name, kind) in [("Env", "trait"), ("IoError", "struct"), ("Result", "enum")] {
            let label = type_label(name, kind);
            let shown: String = label
                .spans
                .iter()
                .map(|span| match span {
                    CodeLabelSpan::CodeRange(range) => {
                        &label.code[range.start as usize..range.end as usize]
                    }
                    CodeLabelSpan::Literal(literal) => &literal.text,
                })
                .collect();
            assert_eq!(shown, format!("{name} {kind}"));
            assert_eq!(
                &shown[label.filter_range.start as usize..label.filter_range.end as usize],
                name,
            );
        }
    }

    #[test]
    fn callable_labels_show_and_filter_the_function_name() {
        for (name, detail, expected) in [
            (
                "write_out",
                Some("fn(data: [u8]) fails { std.sys.IoError }"),
                "write_out(data: [u8]) fails { std.sys.IoError }",
            ),
            (
                "map",
                Some("pub fn Vec.map<T>(view self: Vec<T>) -> Vec<T>"),
                "map<T>(view self: Vec<T>) -> Vec<T>",
            ),
            ("greet", None, "greet()"),
        ] {
            let label = callable_label(name, detail);
            let CodeLabelSpan::CodeRange(span) = &label.spans[0] else {
                panic!("expected one code span");
            };
            let shown = &label.code[span.start as usize..span.end as usize];
            assert_eq!(shown, expected);
            assert_eq!(
                &shown[label.filter_range.start as usize..label.filter_range.end as usize],
                name,
            );
        }
    }
}
