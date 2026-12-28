//! Friendly display names and built-in repositories for popular CLI tools.

/// Built-in GitHub repository rule for one known CLI executable stem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KnownRepo {
    /// Executable stem (without extension).
    pub(crate) stem: &'static str,
    /// Display name shown in the inventory and used to match the rule.
    pub(crate) name: &'static str,
    /// GitHub `owner/repo` identifier.
    pub(crate) repo: &'static str,
    /// Preferred release tag prefix in repositories with several products.
    pub(crate) tag_prefix: Option<&'static str>,
}

/// Built-in GitHub repository rules for known CLI executable stems.
const GITHUB_REPOS: &[KnownRepo] = &[
    KnownRepo {
        stem: "codex",
        name: "Codex CLI",
        repo: "openai/codex",
        tag_prefix: None,
    },
    KnownRepo {
        stem: "claude",
        name: "Claude Code",
        repo: "anthropics/claude-code",
        tag_prefix: None,
    },
    KnownRepo {
        stem: "opencode",
        name: "OpenCode",
        repo: "sst/opencode",
        tag_prefix: None,
    },
    KnownRepo {
        stem: "kimi",
        name: "Kimi Code",
        repo: "MoonshotAI/kimi-code",
        tag_prefix: Some("@moonshot-ai/kimi-code@"),
    },
    KnownRepo {
        stem: "chai",
        name: "chai",
        repo: "XopoIII/chai",
        tag_prefix: None,
    },
    KnownRepo {
        stem: "fd",
        name: "fd",
        repo: "sharkdp/fd",
        tag_prefix: None,
    },
];

/// Human-readable name for a known CLI executable stem.
pub(super) fn friendly_name(stem: &str) -> Option<String> {
    let lower = stem.to_ascii_lowercase();
    if lower == "kimi" {
        return Some("Kimi Code".to_owned());
    }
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

/// Built-in GitHub repository rules.
pub(super) fn known_repo_rules() -> impl Iterator<Item = KnownRepo> {
    GITHUB_REPOS.iter().copied()
}

/// Built-in GitHub repository rule for a known CLI executable stem.
pub(super) fn known_repo_for_stem(stem: &str) -> Option<KnownRepo> {
    let lower = stem.to_ascii_lowercase();
    GITHUB_REPOS
        .iter()
        .copied()
        .find(|entry| entry.stem == lower)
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
        assert_eq!(friendly_name("kimi").as_deref(), Some("Kimi Code"));
        assert_eq!(friendly_name("antigravity"), None);
        assert_eq!(friendly_name("antigravity-cli"), None);
        assert_eq!(friendly_name("mytool"), None);
        assert_eq!(
            known_repo_for_stem("codex").map(|rule| rule.repo),
            Some("openai/codex")
        );
        assert_eq!(
            known_repo_for_stem("claude").map(|rule| rule.repo),
            Some("anthropics/claude-code")
        );
        assert_eq!(
            known_repo_for_stem("opencode").map(|rule| rule.repo),
            Some("sst/opencode")
        );
        assert_eq!(
            known_repo_for_stem("kimi").map(|rule| (rule.name, rule.repo, rule.tag_prefix)),
            Some((
                "Kimi Code",
                "MoonshotAI/kimi-code",
                Some("@moonshot-ai/kimi-code@")
            ))
        );
        assert_eq!(
            known_repo_for_stem("chai").map(|rule| rule.repo),
            Some("XopoIII/chai")
        );
        assert_eq!(
            known_repo_for_stem("fd").map(|rule| rule.repo),
            Some("sharkdp/fd")
        );
        assert_eq!(known_repo_for_stem("antigravity"), None);
        assert_eq!(
            known_repo_for_stem("Codex").map(|rule| rule.repo),
            Some("openai/codex")
        );
        assert_eq!(direct_cli_id_for_stem("agy"), Some("agy"));
        assert_eq!(direct_cli_id_for_stem("AGY"), Some("agy"));
        assert_eq!(direct_cli_id_for_stem("antigravity"), None);
        assert_eq!(direct_cli_id_for_stem("codex"), None);
    }
}
