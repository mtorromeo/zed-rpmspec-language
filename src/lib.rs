mod specls;

use specls::Specls;
use zed_extension_api::{
    self as zed, serde_json, settings::LspSettings, LanguageServerId, Result, Worktree,
};

const SERVER_BINARY: &str = "rpm_lsp_server";

struct RPMSpecExtension {
    specls: Specls,
}

/// The binary of a server, which also names its settings.
fn binary_name(language_server_id: &LanguageServerId) -> &'static str {
    if language_server_id.as_ref() == specls::NAME {
        specls::NAME
    } else {
        SERVER_BINARY
    }
}

impl zed::Extension for RPMSpecExtension {
    fn new() -> Self {
        Self {
            specls: Specls::default(),
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let name = binary_name(language_server_id);
        let binary = LspSettings::for_worktree(name, worktree)
            .ok()
            .and_then(|settings| settings.binary);

        let path = binary
            .as_ref()
            .and_then(|binary| binary.path.clone())
            .or_else(|| worktree.which(name));
        let command = match path {
            Some(path) => path,
            None if name == specls::NAME => self.specls.download(language_server_id)?,
            None => return Err(format!(
                "{SERVER_BINARY} must be installed manually. See https://github.com/dcermak/rpm-spec-language-server."
            )),
        };

        let args = binary
            .as_ref()
            .and_then(|binary| binary.arguments.clone())
            .unwrap_or_else(|| vec!["--stdio".to_string()]);

        let mut env = worktree.shell_env();
        if let Some(extra) = binary.and_then(|binary| binary.env) {
            env.extend(extra);
        }

        Ok(zed::Command { command, args, env })
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>> {
        LspSettings::for_worktree(binary_name(language_server_id), worktree)
            .map(|lsp_settings| lsp_settings.initialization_options.clone())
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let name = binary_name(language_server_id);
        let settings = LspSettings::for_worktree(name, worktree)
            .ok()
            .and_then(|lsp_settings| lsp_settings.settings.clone())
            .unwrap_or_default();

        Ok(Some(serde_json::json!({
            name: settings
        })))
    }
}

zed::register_extension!(RPMSpecExtension);
