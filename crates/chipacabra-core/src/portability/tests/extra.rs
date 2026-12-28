use super::*;

#[test]
fn winget_export_matches_schema_order_and_empty_case() {
    let profile = sample_profile();
    let packages = vec![
        WingetPackage {
            id: "Mozilla.Firefox".to_owned(),
            name: "Firefox".to_owned(),
            source: "winget".to_owned(),
        },
        WingetPackage {
            id: "Store.App".to_owned(),
            name: "Store App".to_owned(),
            source: "msstore".to_owned(),
        },
    ];
    let text = export(
        Format::Winget,
        &ExportInput {
            profile: &profile,
            apps: &[],
            winget_packages: &packages,
            brew_taps: &[],
        },
    )
    .expect("exports");
    assert!(!text.contains("CreationDate"));
    assert!(!text.contains("WinGetVersion"));
    let value: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
    assert_eq!(value["$schema"], WINGET_SCHEMA);
    let ids: Vec<&str> = value["Sources"][0]["Packages"]
        .as_array()
        .expect("packages array")
        .iter()
        .map(|item| item["PackageIdentifier"].as_str().expect("id"))
        .collect();
    assert_eq!(ids, ["7zip.7zip", "Mozilla.Firefox"]);
    assert_eq!(value["Sources"][0]["SourceDetails"]["Name"], "winget");
    let document = parse_winget(&text).expect("parses winget export");
    assert_eq!(document.sources.len(), 1);

    let empty = export(
        Format::Winget,
        &ExportInput {
            profile: &Profile::default(),
            apps: &[],
            winget_packages: &[],
            brew_taps: &[],
        },
    )
    .expect("exports empty");
    let document = parse_winget(&empty).expect("parses empty");
    assert_eq!(document.sources, Vec::new());
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one fixture exercises all winget sources and fallback paths"
)]
fn winget_import_maps_sources_names_fallbacks_and_invalid_ids() {
    let document = WingetExportDocument {
        schema: WINGET_SCHEMA.to_owned(),
        sources: vec![
            WingetSource {
                packages: vec![
                    WingetPackageRef {
                        package_identifier: "7zip.7zip".to_owned(),
                    },
                    WingetPackageRef {
                        package_identifier: "Mozilla.Firefox".to_owned(),
                    },
                    WingetPackageRef {
                        package_identifier: "bad id".to_owned(),
                    },
                ],
                details: WingetSourceDetails {
                    name: "winget".to_owned(),
                    ..WingetSourceDetails::default()
                },
            },
            WingetSource {
                packages: vec![WingetPackageRef {
                    package_identifier: "9NBLGGH4NNS1".to_owned(),
                }],
                details: WingetSourceDetails {
                    name: "msstore".to_owned(),
                    ..WingetSourceDetails::default()
                },
            },
            WingetSource {
                packages: vec![WingetPackageRef {
                    package_identifier: "Custom.Pkg".to_owned(),
                }],
                details: WingetSourceDetails {
                    name: "private".to_owned(),
                    ..WingetSourceDetails::default()
                },
            },
        ],
        winget_version: Some("1.0.0".to_owned()),
        creation_date: None,
    };
    let text = render_winget(&document).expect("serializes");
    let apps = vec![
        app(
            "7-Zip 26.02 (x64)",
            InstallSource::WindowsRegistry,
            AppMeta::default(),
        ),
        app(
            "Microsoft Edge",
            InstallSource::AppxPackage,
            AppMeta::default(),
        ),
    ];
    let packages = vec![
        WingetPackage {
            id: "7zip.7zip".to_owned(),
            name: "7-Zip".to_owned(),
            source: "winget".to_owned(),
        },
        WingetPackage {
            id: "9NBLGGH4NNS1".to_owned(),
            name: "Microsoft Edge".to_owned(),
            source: "msstore".to_owned(),
        },
    ];
    let empty = Profile::default();
    let context = ImportContext {
        profile: &empty,
        apps: &apps,
        winget_packages: &packages,
    };
    let plan = plan_import(Format::Winget, &text, &context).expect("plans");
    assert_eq!(plan.additions.len(), 3);
    assert_eq!(plan.skipped.len(), 2);
    let seven = plan
        .additions
        .iter()
        .find(|rule| rule.id == "7zip.7zip")
        .expect("7-Zip rule");
    assert_eq!(seven.provider, "winget");
    assert_eq!(seven.name, "7-Zip 26.02 (x64)");
    let firefox = plan
        .additions
        .iter()
        .find(|rule| rule.id == "Mozilla.Firefox")
        .expect("Firefox rule");
    assert_eq!(firefox.name, "Mozilla.Firefox");
    let store = plan
        .additions
        .iter()
        .find(|rule| rule.provider == "msstore")
        .expect("msstore rule");
    assert_eq!(store.id, "9NBLGGH4NNS1");
    assert_eq!(store.name, "Microsoft Edge");
    assert!(
        plan.skipped
            .iter()
            .any(|skip| skip.reason.contains("invalid package"))
    );
    assert!(
        plan.skipped
            .iter()
            .any(|skip| skip.reason.contains("unsupported winget source"))
    );

    let mut imported = Profile::default();
    apply_import(&mut imported, &plan);
    let exported = export(
        Format::Winget,
        &ExportInput {
            profile: &imported,
            apps: &[],
            winget_packages: &[],
            brew_taps: &[],
        },
    )
    .expect("exports");
    let round_trip = parse_winget(&exported).expect("parses");
    let ids: Vec<&str> = round_trip.sources[0]
        .packages
        .iter()
        .map(|package| package.package_identifier.as_str())
        .collect();
    assert_eq!(ids, ["7zip.7zip", "Mozilla.Firefox"]);
}

#[test]
fn portable_identifiers_serialize_without_empty_fields() {
    let mut identifiers = PortableIdentifiers::default();
    assert_eq!(
        serde_json::to_string(&identifiers).expect("serializes"),
        "{}"
    );
    identifiers.cask = Some("firefox".to_owned());
    identifiers.adam_id = Some(42);
    let value = serde_json::to_value(&identifiers).expect("serializes");
    assert_eq!(value["cask"], "firefox");
    assert_eq!(value["adamId"], 42);
    assert!(value.get("formula").is_none());
}
