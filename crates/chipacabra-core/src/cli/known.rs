//! Friendly display names and built-in repositories for popular CLI tools.

/// Human-readable name for a known CLI executable stem.
pub(super) fn friendly_name(stem: &str) -> Option<String> {
    let lower = stem.to_ascii_lowercase();
    let name = match lower.as_str() {
        "codex" => "Codex CLI",
        "claude" => "Claude Code",
        "gemini" => "Gemini CLI",
        "antigravity" | "antigravity-cli" => "Antigravity CLI",
        "opencode" => "OpenCode",
        "aider" | "aider-chat" => "Aider",
        "cursor-agent" => "Cursor CLI",
        "copilot" => "GitHub Copilot CLI",
        "qwen" => "Qwen Code",
        "crush" => "Crush",
        "goose" => "Goose",
        "amp" => "Amp",
        "cline" => "Cline CLI",
        "continue" => "Continue CLI",
        "kilo" => "Kilo Code CLI",
        "roo" => "Roo Code CLI",
        _ => return None,
    };
    Some(name.to_owned())
}

/// Known GitHub repository hosting releases for a CLI display name.
pub(crate) fn known_repo(name: &str) -> Option<&'static str> {
    match name {
        "Codex CLI" => Some("openai/codex"),
        "Claude Code" => Some("anthropics/claude-code"),
        "Gemini CLI" => Some("google-gemini/gemini-cli"),
        "OpenCode" => Some("sst/opencode"),
        "Aider" => Some("Aider-AI/aider"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{friendly_name, known_repo};

    #[test]
    fn maps_popular_cli_names() {
        assert_eq!(friendly_name("codex").as_deref(), Some("Codex CLI"));
        assert_eq!(
            friendly_name("antigravity-cli").as_deref(),
            Some("Antigravity CLI")
        );
        assert_eq!(friendly_name("mytool"), None);
        assert_eq!(known_repo("Codex CLI"), Some("openai/codex"));
    }
}
