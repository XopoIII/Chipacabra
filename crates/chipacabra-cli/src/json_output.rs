//! Versioned JSON envelopes for CLI `--json` output.

use anyhow::Result;
use serde::Serialize;
use serde_json::{Value, json};

/// Versioned schema identifier shared by every `cpc ... --json` command.
pub(crate) const SCHEMA: &str = "chipacabra.cli.v1";

/// Wraps command data in the common versioned JSON envelope.
pub(crate) fn envelope<T: Serialize>(command: &str, data: &T) -> Result<Value> {
    Ok(json!({
        "schema": SCHEMA,
        "command": command,
        "data": data,
    }))
}

/// Prints the versioned JSON envelope for one command.
pub(crate) fn print_json<T: Serialize>(command: &str, data: &T) -> Result<()> {
    let value = envelope(command, data)?;
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{SCHEMA, envelope};

    #[test]
    fn every_json_command_uses_the_versioned_envelope() {
        let commands = [
            "scan",
            "check",
            "show",
            "upgrade",
            "open",
            "self-update",
            "doctor",
            "leftovers",
            "startup",
            "associations",
            "clean",
            "maintenance",
            "uninstall",
            "orphans",
            "quarantine",
            "history",
            "storage",
        ];
        for command in commands {
            let value = envelope(command, &serde_json::json!({"ok": true})).expect("envelope");
            assert_eq!(value["schema"], SCHEMA);
            assert_eq!(value["command"], command);
            assert_eq!(value["data"]["ok"], true);
            assert_eq!(value.as_object().expect("object").len(), 3);
        }
    }

    #[test]
    fn schema_is_explicit_and_stable() {
        assert_eq!(SCHEMA, "chipacabra.cli.v1");
    }
}
