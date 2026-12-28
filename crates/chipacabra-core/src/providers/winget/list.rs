//! Parsing of `winget list` table rows.

use super::looks_like_version;

/// One row parsed from the `winget list` table.
pub(super) struct ListRow {
    /// Display name.
    pub(super) name: String,
    /// Package identifier.
    pub(super) id: String,
    /// Source name (`winget` or `msstore`).
    pub(super) source: String,
}

/// Application names in the `winget list` table that have a package id.
#[cfg(any(windows, test))]
pub(super) fn parse_list_names(text: &str) -> Vec<String> {
    parse_list_rows(text)
        .into_iter()
        .map(|row| row.name)
        .collect()
}

/// Packages in the `winget list` table that have a package id.
#[cfg(any(windows, test))]
pub(super) fn parse_list_packages(text: &str) -> Vec<crate::portability::WingetPackage> {
    parse_list_rows(text)
        .into_iter()
        .map(|row| crate::portability::WingetPackage {
            id: row.id,
            name: row.name,
            source: row.source,
        })
        .collect()
}

/// Parses every `winget list` row with a package id.
#[cfg(any(windows, test))]
fn parse_list_rows(text: &str) -> Vec<ListRow> {
    text.lines().filter_map(parse_list_row).collect()
}

/// Parses one `winget list` line into its display name, id and source.
#[cfg(any(windows, test))]
fn parse_list_row(line: &str) -> Option<ListRow> {
    let mut columns: Vec<&str> = line
        .split("  ")
        .map(str::trim)
        .filter(|column| !column.is_empty())
        .collect();
    let source = if let Some(&source) = columns.last()
        && matches!(source, "winget" | "msstore")
    {
        columns.pop();
        source
    } else {
        let last = columns.last_mut()?;
        let (rest, source) = if let Some(rest) = last.strip_suffix(" winget") {
            // A long Available cell can leave only one space before Source,
            // so the source is still attached to the previous column.
            (rest, "winget")
        } else {
            (last.strip_suffix(" msstore")?, "msstore")
        };
        *last = rest.trim_end();
        source
    };
    let len = columns.len();
    if len < 3 {
        return None;
    }
    // Rows with an available upgrade carry two trailing version columns;
    // rows without one carry only the installed version.
    let has_available =
        len >= 4 && looks_like_version(columns[len - 2]) && looks_like_version(columns[len - 1]);
    let id_index = if has_available { len - 3 } else { len - 2 };
    let id = columns[id_index];
    let valid_id = !id.is_empty() && !id.chars().any(char::is_whitespace) && id.contains('.');
    if !valid_id || id_index == 0 {
        return None;
    }
    Some(ListRow {
        name: columns[..id_index].join("  "),
        id: id.to_owned(),
        source: source.to_owned(),
    })
}
