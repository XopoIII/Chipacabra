//! Friendly display names and built-in repositories for popular CLI tools.

/// Human-readable name for a known CLI executable stem.
pub(super) fn friendly_name(stem: &str) -> Option<String> {
    let lower = stem.to_ascii_lowercase();
    let name = match lower.as_str() {
        "codex" => "Codex CLI",
        "claude" => "Claude Code",
        "gemini" => "Gemini CLI",
        "agy" => "Antigravity CLI",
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

/// Built-in GitHub repository rules: executable stem, display name, repository.
const GITHUB_REPOS: [(&str, &str, &str); 3] = [
    ("codex", "Codex CLI", "openai/codex"),
    ("claude", "Claude Code", "anthropics/claude-code"),
    ("opencode", "OpenCode", "sst/opencode"),
];

/// Display names paired with built-in GitHub repositories.
pub(super) fn known_repo_rules() -> impl Iterator<Item = (&'static str, &'static str)> {
    GITHUB_REPOS.iter().map(|(_, name, repo)| (*name, *repo))
}

/// Built-in GitHub repository for a known CLI executable stem.
pub(super) fn known_repo_for_stem(stem: &str) -> Option<&'static str> {
    let lower = stem.to_ascii_lowercase();
    GITHUB_REPOS
        .iter()
        .find(|(known, _, _)| *known == lower)
        .map(|(_, _, repo)| *repo)
}

/// Built-in direct-manifest identifier for a known CLI executable stem.
pub(super) fn direct_cli_id_for_stem(stem: &str) -> Option<&'static str> {
    match stem.to_ascii_lowercase().as_str() {
        "agy" => Some("agy"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{direct_cli_id_for_stem, friendly_name, known_repo_for_stem};

    #[test]
    fn maps_popular_cli_names() {
        assert_eq!(friendly_name("codex").as_deref(), Some("Codex CLI"));
        assert_eq!(friendly_name("claude").as_deref(), Some("Claude Code"));
        assert_eq!(friendly_name("agy").as_deref(), Some("Antigravity CLI"));
        assert_eq!(friendly_name("antigravity"), None);
        assert_eq!(friendly_name("antigravity-cli"), None);
        assert_eq!(friendly_name("mytool"), None);
        assert_eq!(known_repo_for_stem("codex"), Some("openai/codex"));
        assert_eq!(
            known_repo_for_stem("claude"),
            Some("anthropics/claude-code")
        );
        assert_eq!(known_repo_for_stem("opencode"), Some("sst/opencode"));
        assert_eq!(known_repo_for_stem("antigravity"), None);
        assert_eq!(known_repo_for_stem("Codex"), Some("openai/codex"));
        assert_eq!(direct_cli_id_for_stem("agy"), Some("agy"));
        assert_eq!(direct_cli_id_for_stem("AGY"), Some("agy"));
        assert_eq!(direct_cli_id_for_stem("antigravity"), None);
        assert_eq!(direct_cli_id_for_stem("codex"), None);
    }
}
