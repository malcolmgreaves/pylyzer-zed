use zed_extension_api::{
    self as zed, Command, LanguageServerId, Result as ZedResult, Worktree, serde_json::Value,
    settings::LspSettings,
};

struct Pylyzer;

impl Pylyzer {
    fn lsp_setting<F>(
        &self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
        settings_extractor: F,
    ) -> ZedResult<Option<Value>>
    where
        F: Fn(LspSettings) -> Option<Value>,
    {
        let settings: Value = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(settings_extractor)
            .unwrap_or_default();
        Ok(Some(settings))
    }
}

impl zed::Extension for Pylyzer {
    fn new() -> Self {
        Self {}
    }

    fn language_server_command(
        &mut self,
        _: &LanguageServerId,
        worktree: &Worktree,
    ) -> ZedResult<Command> {
        let env = worktree.shell_env();

        if let Ok(lsp_settings) = LspSettings::for_worktree("pylyzer", worktree) {
            if let Some(binary) = lsp_settings.binary {
                if let Some(path) = binary.path {
                    let args = binary.arguments.unwrap_or(vec![]);
                    return Ok(zed::Command {
                        command: path,
                        args,
                        env,
                    });
                }
            }
        }

        let path = worktree
            .which("pylyzer")
            .ok_or_else(|| "pylyzer must be installed and available in $PATH.".to_string())?;

        Ok(zed::Command {
            command: path,
            args: vec![],
            env: env,
        })
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> ZedResult<Option<Value>> {
        self.lsp_setting(language_server_id, worktree, |lsp_settings| {
            lsp_settings.initialization_options.clone()
        })
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> ZedResult<Option<Value>> {
        self.lsp_setting(language_server_id, worktree, |lsp_settings| {
            lsp_settings.settings.clone()
        })
    }
}

zed::register_extension!(Pylyzer);
