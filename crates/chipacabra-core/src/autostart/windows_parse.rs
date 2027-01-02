//! Pure parsers for Windows autostart sources (unit-testable on any host).

use std::collections::BTreeMap;

use super::windows_tasks::windows_command_program;
use super::{StartupEntry, StartupScope, StartupSource, StartupState, StartupTrigger};

/// Parses the 12-byte `StartupApproved` value: even first byte means enabled.
pub(crate) fn parse_startup_approved(bytes: &[u8]) -> StartupState {
    match bytes.first() {
        Some(byte) if byte % 2 == 0 => StartupState::Enabled,
        Some(_) => StartupState::Disabled,
        None => StartupState::Unknown,
    }
}

/// Parsed fields of one Task Scheduler XML document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TaskXml {
    /// Action command.
    pub(crate) command: String,
    /// Action arguments.
    pub(crate) arguments: String,
    /// Task trigger classification.
    pub(crate) trigger: StartupTrigger,
    /// Enabled state.
    pub(crate) state: StartupState,
    /// Task is hidden from the Task Scheduler UI.
    pub(crate) hidden: bool,
    /// Principal user id, when present.
    pub(crate) user: Option<String>,
    /// Trigger element names used in the detail string.
    pub(crate) trigger_names: Vec<String>,
}

/// Returns the first element child with the given local name.
fn child<'a, 'input>(
    node: roxmltree::Node<'a, 'input>,
    name: &str,
) -> Option<roxmltree::Node<'a, 'input>> {
    node.children()
        .find(|child| child.is_element() && child.tag_name().name() == name)
}

/// Returns the trimmed text of a named child element.
fn text_of(node: roxmltree::Node<'_, '_>, name: &str) -> Option<String> {
    child(node, name)
        .and_then(|node| node.text())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Whether a named boolean child element is true.
fn flag(node: roxmltree::Node<'_, '_>, name: &str) -> bool {
    text_of(node, name).is_some_and(|value| value.eq_ignore_ascii_case("true"))
}

/// Parses a scheduled task XML definition.
pub(crate) fn parse_task_xml(text: &str) -> Option<TaskXml> {
    let document = roxmltree::Document::parse(text).ok()?;
    let root = document.root_element();
    if root.tag_name().name() != "Task" {
        return None;
    }

    let actions = child(root, "Actions")?;
    let exec = child(actions, "Exec");
    let (command, arguments) = if let Some(exec) = exec {
        let command = text_of(exec, "Command")?;
        (command, text_of(exec, "Arguments").unwrap_or_default())
    } else {
        let handler = child(actions, "ComHandler")?;
        let class_id = text_of(handler, "ClassId")?;
        (format!("COM handler {class_id}"), String::new())
    };

    let settings = child(root, "Settings");
    let hidden = settings.is_some_and(|settings| flag(settings, "Hidden"));
    let settings_enabled = settings.is_none_or(|settings| {
        text_of(settings, "Enabled").is_none_or(|value| !value.eq_ignore_ascii_case("false"))
    });

    let mut trigger_names = Vec::new();
    let mut trigger = StartupTrigger::Unknown;
    let mut enabled_triggers = 0usize;
    let mut total_triggers = 0usize;
    if let Some(triggers) = child(root, "Triggers") {
        for node in triggers.children().filter(roxmltree::Node::is_element) {
            let name = node.tag_name().name();
            if !name.ends_with("Trigger") {
                continue;
            }
            total_triggers += 1;
            let enabled =
                text_of(node, "Enabled").is_none_or(|value| !value.eq_ignore_ascii_case("false"));
            if enabled {
                enabled_triggers += 1;
            }
            let kind = match name {
                "BootTrigger" => StartupTrigger::Boot,
                "LogonTrigger" => StartupTrigger::Login,
                "CalendarTrigger" | "TimeTrigger" | "DailyTrigger" | "MonthlyTrigger"
                | "MonthlyDOWTrigger" | "WeeklyTrigger" | "IdleTrigger" => StartupTrigger::Periodic,
                "EventTrigger" | "RegistrationTrigger" => StartupTrigger::OnDemand,
                _ => continue,
            };
            if enabled && trigger_rank(kind) > trigger_rank(trigger) {
                trigger = kind;
            }
            let short = name.trim_end_matches("Trigger").to_owned();
            if !trigger_names.contains(&short) {
                trigger_names.push(short);
            }
        }
    }

    let state = if !settings_enabled || (total_triggers > 0 && enabled_triggers == 0) {
        StartupState::Disabled
    } else {
        StartupState::Enabled
    };
    let principal = child(root, "Principals").and_then(|principals| child(principals, "Principal"));
    let user = principal.and_then(|principal| text_of(principal, "UserId"));

    Some(TaskXml {
        command,
        arguments,
        trigger,
        state,
        hidden,
        user,
        trigger_names,
    })
}

/// Sort key for trigger priority in the detail/primary trigger.
fn trigger_rank(trigger: StartupTrigger) -> u8 {
    match trigger {
        StartupTrigger::Boot => 4,
        StartupTrigger::Login => 3,
        StartupTrigger::Periodic => 2,
        StartupTrigger::OnDemand => 1,
        StartupTrigger::Unknown | StartupTrigger::Shell => 0,
    }
}

/// Extracts the value of `name="..."` from a CIM instance string.
pub(crate) fn cim_instance_name(raw: &str, field: &str) -> Option<String> {
    let needle = format!("{field}=\"");
    let start = raw.find(&needle)? + needle.len();
    let end = raw[start..].find('"')? + start;
    Some(raw[start..end].to_owned())
}

/// Resolves a WMI binding reference emitted either as a plain name, a CIM
/// reference string (`Class.Name="Foo"`) or a nested object (`{"Name":"Foo"}`).
fn binding_name(value: &serde_json::Value, key: &str) -> Option<String> {
    match value.get(key) {
        Some(serde_json::Value::String(raw)) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return None;
            }
            cim_instance_name(trimmed, "Name").or_else(|| Some(trimmed.to_owned()))
        }
        Some(serde_json::Value::Object(map)) => map
            .get("Name")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned),
        _ => None,
    }
}

/// Parses the JSON emitted by the WMI subscription query.
pub(crate) fn parse_wmi_subscriptions(text: &str) -> Vec<StartupEntry> {
    let Ok(document) = serde_json::from_str::<serde_json::Value>(text.trim()) else {
        return Vec::new();
    };
    let array = |value: &serde_json::Value, key: &str| -> Vec<serde_json::Value> {
        match value.get(key) {
            Some(serde_json::Value::Array(items)) => items.clone(),
            Some(item @ serde_json::Value::Object(_)) => vec![item.clone()],
            _ => Vec::new(),
        }
    };
    let get = |value: &serde_json::Value, key: &str| -> Option<String> {
        value
            .get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    let filters: BTreeMap<String, String> = array(&document, "filters")
        .into_iter()
        .filter_map(|filter| {
            let name = get(&filter, "Name")?;
            let query = get(&filter, "Query").unwrap_or_default();
            Some((name, query))
        })
        .collect();
    let consumers: BTreeMap<String, (String, String)> = array(&document, "consumers")
        .into_iter()
        .filter_map(|consumer| {
            let name = get(&consumer, "Name")?;
            let kind = get(&consumer, "Kind").unwrap_or_else(|| "consumer".to_owned());
            let command = get(&consumer, "CommandLineTemplate")
                .or_else(|| get(&consumer, "ScriptText"))
                .unwrap_or_default();
            Some((name, (kind, command)))
        })
        .collect();
    let mut used = BTreeMap::new();
    for binding in array(&document, "bindings") {
        let Some(consumer) = binding_name(&binding, "Consumer") else {
            continue;
        };
        let filter_name = binding_name(&binding, "Filter");
        let query = filter_name
            .as_deref()
            .and_then(|name| filters.get(name).cloned())
            .unwrap_or_default();
        let detail = match (filter_name, query.is_empty()) {
            (Some(name), false) => format!("{name}: {query}"),
            (Some(name), true) => name,
            (None, false) => query,
            (None, true) => String::new(),
        };
        used.insert(consumer, detail);
    }
    let mut entries = Vec::new();
    for (name, (kind, command)) in consumers {
        let Some(query) = used.get(&name) else {
            continue;
        };
        let normalized = super::expand_env_vars_for_windows(&command);
        let mut entry = StartupEntry::new(
            format!("wmi:{name}"),
            name.clone(),
            StartupSource::WmiSubscription,
            StartupScope::Machine,
            StartupTrigger::OnDemand,
            r"root\subscription",
            normalized.clone(),
        );
        entry.program = windows_command_program(&normalized);
        entry.advanced = true;
        entry.hidden = true;
        entry.detail = format!(
            "{kind}{}",
            if query.is_empty() {
                String::new()
            } else {
                format!("; query {query}")
            }
        );
        entries.push(entry.detect_orphan());
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::{
        TaskXml, cim_instance_name, parse_startup_approved, parse_task_xml, parse_wmi_subscriptions,
    };
    use crate::autostart::{StartupState, StartupTrigger};

    #[test]
    fn reads_startup_approved_flags() {
        assert_eq!(parse_startup_approved(&[2, 0, 0, 0]), StartupState::Enabled);
        assert_eq!(
            parse_startup_approved(&[3, 0, 0, 0]),
            StartupState::Disabled
        );
        assert_eq!(parse_startup_approved(&[6]), StartupState::Enabled);
        assert_eq!(parse_startup_approved(&[7]), StartupState::Disabled);
        assert_eq!(parse_startup_approved(&[]), StartupState::Unknown);
    }

    #[test]
    fn parses_hidden_logon_task() {
        let xml = r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Author>Example</Author></RegistrationInfo>
  <Triggers>
    <LogonTrigger><Enabled>true</Enabled><UserId>DOMAIN\user</UserId></LogonTrigger>
  </Triggers>
  <Principals><Principal id="Author"><UserId>DOMAIN\user</UserId></Principal></Principals>
  <Settings><Hidden>true</Hidden><Enabled>true</Enabled></Settings>
  <Actions><Exec><Command>"C:\Program Files\App\app.exe"</Command><Arguments>--silent</Arguments></Exec></Actions>
</Task>"#;
        let task: TaskXml = parse_task_xml(xml).expect("task parses");
        assert_eq!(task.command, "\"C:\\Program Files\\App\\app.exe\"");
        assert_eq!(task.arguments, "--silent");
        assert_eq!(task.trigger, StartupTrigger::Login);
        assert_eq!(task.state, StartupState::Enabled);
        assert!(task.hidden);
        assert_eq!(task.user.as_deref(), Some("DOMAIN\\user"));
        assert_eq!(task.trigger_names, vec!["Logon"]);
    }

    #[test]
    fn disabled_task_and_boot_priority() {
        let xml = r"<Task>
  <Triggers>
    <LogonTrigger><Enabled>false</Enabled></LogonTrigger>
    <BootTrigger><Enabled>true</Enabled></BootTrigger>
    <CalendarTrigger><Enabled>true</Enabled></CalendarTrigger>
  </Triggers>
  <Settings><Hidden>false</Hidden><Enabled>false</Enabled></Settings>
  <Actions><Exec><Command>C:\app.exe</Command></Exec></Actions>
</Task>";
        let task = parse_task_xml(xml).expect("task parses");
        assert_eq!(task.trigger, StartupTrigger::Boot);
        assert_eq!(task.state, StartupState::Disabled);
    }

    #[test]
    fn parses_cim_consumer_reference() {
        assert_eq!(
            cim_instance_name(
                r#"CommandLineEventConsumer.Name="Evil",Filter="__EventFilter.Name=\"F\"""#,
                "Name"
            )
            .as_deref(),
            Some("Evil")
        );
    }

    #[test]
    fn parses_wmi_consumers_and_bindings() {
        let json = r#"{
          "filters": [{"Name":"F1","Query":"SELECT * FROM __InstanceCreationEvent"}],
          "consumers": [{"Name":"C1","Kind":"CommandLineEventConsumer","CommandLineTemplate":"powershell.exe -enc AAA"}],
          "bindings": [{"Filter":"__EventFilter.Name=\"F1\"","Consumer":"CommandLineEventConsumer.Name=\"C1\""}]
        }"#;
        let entries = parse_wmi_subscriptions(json);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "C1");
        assert_eq!(entries[0].program.as_deref(), Some("powershell.exe"));
        assert!(entries[0].hidden);
        assert!(entries[0].detail.contains("F1"));

        let plain_json = r#"{
          "filters": [{"Name":"SCM Event Log Filter","Query":"select * from MSFT_SCMEventLogEvent"}],
          "consumers": [{"Name":"SCM Event Log Consumer","Kind":"NTEventLogEventConsumer","CommandLineTemplate":null,"ScriptText":null}],
          "bindings": [{"Filter":"SCM Event Log Filter","Consumer":"SCM Event Log Consumer"}]
        }"#;
        let plain = parse_wmi_subscriptions(plain_json);
        assert_eq!(plain.len(), 1);
        assert_eq!(plain[0].name, "SCM Event Log Consumer");
        assert!(plain[0].detail.contains("SCM Event Log Filter"));
    }
}
