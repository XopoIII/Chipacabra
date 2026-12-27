//! Friendly display names and built-in repositories for popular CLI tools.

/// Human-readable name for a known CLI executable stem.
pub(super) fn friendly_name(stem: &str) -> Option<String> {
    let lower = stem.to_ascii_lowercase();
    let name = match lower.as_str() {
        "codex" => "Codex CLI",
        "claude" => "Claude Code",
        "gemini" => "Gemini CLI",
        "agy" | "antigravity" | "antigravity-cli" => "Antigravity CLI",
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

/// Known GitHub repository hosting standalone CLI binary releases for a CLI display name.
pub(crate) fn known_repo(name: &str) -> Option<&'static str> {
    match name {
        "Codex CLI" => Some("openai/codex"),
        "Claude Code" => Some("anthropics/claude-code"),
        "OpenCode" => Some("sst/opencode"),
        _ => None,
    }
}

/// Known direct-manifest identifier for a standalone CLI tool not hosted on GitHub Releases.
pub(crate) fn direct_cli_id(name: &str) -> Option<&'static str> {
    match name {
        "Antigravity CLI" => Some("agy"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{direct_cli_id, friendly_name, known_repo};

    #[test]
    fn maps_popular_cli_names() {
        assert_eq!(friendly_name("codex").as_deref(), Some("Codex CLI"));
        assert_eq!(friendly_name("claude").as_deref(), Some("Claude Code"));
        assert_eq!(friendly_name("agy").as_deref(), Some("Antigravity CLI"));
        assert_eq!(
            friendly_name("antigravity-cli").as_deref(),
            Some("Antigravity CLI")
        );
        assert_eq!(friendly_name("mytool"), None);
        assert_eq!(known_repo("Codex CLI"), Some("openai/codex"));
        assert_eq!(known_repo("Claude Code"), Some("anthropics/claude-code"));
        assert_eq!(known_repo("OpenCode"), Some("sst/opencode"));
        assert_eq!(known_repo("Aider"), None);
        assert_eq!(direct_cli_id("Antigravity CLI"), Some("agy"));
        assert_eq!(direct_cli_id("Codex CLI"), None);
    }
}
