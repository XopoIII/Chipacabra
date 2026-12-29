use super::{
    GemEnvironment, GemUpdateMode, annotate_required_by, clean_gem_output, filter_default_only,
    gem_output_failed_text, parse_default_only, parse_dependency_graph, parse_gem_env,
    parse_installed, parse_outdated, update_args,
};
use std::path::PathBuf;

#[test]
fn parses_gem_list_and_outdated() {
    assert_eq!(
        parse_installed("default: 1.0\nrake (13.0.6, 12.3.3)\nbad name (1.0)\n"),
        vec![("rake".to_owned(), "13.0.6".to_owned())]
    );
    assert_eq!(
        parse_installed("bundler (default: 4.1.4, 4.1.3)\ndate (3.7.1, default: 3.5.1)\n"),
        vec![
            ("bundler".to_owned(), "4.1.4".to_owned()),
            ("date".to_owned(), "3.7.1".to_owned()),
        ]
    );
    let text = "\
Fetching gem metadata from https://rubygems.org/...
rake (13.0.6 < 13.1.0)
same (1.0 < 1.0)
";
    let items = parse_outdated(text);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name, "rake");
    assert_eq!(items[0].available, "13.1.0");
}

#[test]
fn parses_gem_environment_directories() {
    let env = parse_gem_env(
        "RubyGems Environment:\n  - INSTALLATION DIRECTORY: /Library/Ruby/Gems/2.6.0\n  - USER INSTALLATION DIRECTORY: /Users/me/.gem/ruby/2.6.0\n  - GEM PATHS:\n     - /Library/Ruby/Gems/2.6.0\n",
    );
    assert_eq!(
        env,
        GemEnvironment {
            install_dir: Some(PathBuf::from("/Library/Ruby/Gems/2.6.0")),
            user_install_dir: Some(PathBuf::from("/Users/me/.gem/ruby/2.6.0")),
            executable_dir: None,
        }
    );
    let with_bin = parse_gem_env(
        "  - INSTALLATION DIRECTORY: /gems\n  - USER INSTALLATION DIRECTORY: /home/me/.gem\n  - EXECUTABLE DIRECTORY: /usr/local/bin\n",
    );
    assert_eq!(
        with_bin.executable_dir,
        Some(PathBuf::from("/usr/local/bin"))
    );
}

#[test]
fn chooses_user_install_arguments_for_protected_directory() {
    assert_eq!(
        update_args("rake", GemUpdateMode::Standard, None),
        vec!["update", "--conservative", "--no-document", "rake"]
    );
    assert_eq!(
        update_args("rake", GemUpdateMode::UserInstall, None),
        vec![
            "update",
            "--conservative",
            "--user-install",
            "--no-document",
            "rake"
        ]
    );
    assert_eq!(
        update_args(
            "rake",
            GemUpdateMode::UserInstall,
            Some(std::path::Path::new("/usr/local/bin"))
        ),
        vec![
            "update",
            "--conservative",
            "--user-install",
            "--bindir",
            "/usr/local/bin",
            "--no-document",
            "rake"
        ]
    );
    assert_eq!(
        update_args(
            "rake",
            GemUpdateMode::Standard,
            Some(std::path::Path::new("/usr/local/bin"))
        ),
        vec!["update", "--conservative", "--no-document", "rake"]
    );
}

#[test]
fn parses_default_only_gems_and_filters_their_updates() {
    let text = "bundler (default: 4.1.4)\ndate (3.7.1, default: 3.5.1)\nrake (13.0.6, 12.3.3)\ndefault: 1.0\nbad name (default: 1.0)\n";
    let defaults = parse_default_only(text);
    assert!(defaults.contains("bundler"));
    assert!(!defaults.contains("date"));
    assert!(!defaults.contains("rake"));
    assert_eq!(
        parse_outdated("bundler (default: 4.1.4 < 4.2.0)\nrake (13.0.6 < 13.1.0)\n").len(),
        2
    );
    let filtered = filter_default_only(
        parse_outdated("bundler (default: 4.1.4 < 4.2.0)\nrake (13.0.6 < 13.1.0)\n"),
        &defaults,
    );
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].name, "rake");
}

#[test]
fn annotates_outdated_gems_with_installing_requirers() {
    let graph = parse_dependency_graph(
        "Gem sinatra-4.2.2\n\
         \x20 logger (>= 1.6.0)\n\
         \x20 rack (>= 3.0.0, < 4)\n\
         \x20 rack-test (~> 2, development)\n\
         \n\
         Gem rack-protection-4.2.2\n\
         \x20 rack (>= 3.0.0, < 4)\n\
         \n\
         Gem rack-3.2.9\n\
         \x20 minitest (~> 5.0, development)\n",
    );
    assert_eq!(
        graph.get("rack"),
        Some(&vec!["rack-protection".to_owned(), "sinatra".to_owned()])
    );
    assert_eq!(graph.get("logger"), Some(&vec!["sinatra".to_owned()]));
    assert_eq!(graph.get("rack-test"), None);
    assert_eq!(graph.get("minitest"), None);

    let mut items = parse_outdated("logger (0.9.0 < 1.0.0)\nrack (3.0.0 < 3.2.9)\n");
    annotate_required_by(&mut items, &graph);
    assert_eq!(items[0].name, "logger");
    assert_eq!(items[0].required_by, vec!["sinatra".to_owned()]);
    assert_eq!(items[1].name, "rack");
    assert_eq!(
        items[1].required_by,
        vec!["rack-protection".to_owned(), "sinatra".to_owned()]
    );
}

#[test]
fn strips_broken_extension_warnings_from_gem_output() {
    assert_eq!(
        clean_gem_output(
            "Ignoring ffi-1.15.5 because its extensions are not built. Try: gem pristine ffi --version 1.15.5\nERROR: failed\n"
        ),
        "ERROR: failed"
    );
    assert!(gem_output_failed_text(
        "Updating installed gems\nERROR:  Error installing atomos:\n\tatomos requires Ruby version >= 3.1."
    ));
    assert!(!gem_output_failed_text(
        "Updating installed gems\nInstalling foo-1.0\nGems updated: foo"
    ));
}

#[test]
fn strips_platform_suffixes_from_gem_versions_and_dependency_headers() {
    assert_eq!(
        parse_installed(
            "prism (2.3.0 arm64-darwin, default: 1.8.2)\nnokogiri (1.18.0 x86_64-linux-gnu)\n"
        ),
        vec![
            ("nokogiri".to_owned(), "1.18.0".to_owned()),
            ("prism".to_owned(), "2.3.0".to_owned()),
        ]
    );
    let outdated = parse_outdated(
        "prism (2.3.0 arm64-darwin < 2.4.0 arm64-darwin)\nsame (2.3.0 arm64-darwin < 2.3.0)\n",
    );
    assert_eq!(outdated.len(), 1);
    assert_eq!(outdated[0].name, "prism");
    assert_eq!(outdated[0].installed, "2.3.0");
    assert_eq!(outdated[0].available, "2.4.0");

    let graph = parse_dependency_graph(
        "Gem prism-2.3.0-arm64-darwin\n\
         \x20 logger (>= 1.0)\n\
         \n\
         Gem nokogiri-1.18.0-x86_64-linux-gnu\n\
         \x20 racc (~> 1.4)\n\
         \n\
         Gem foo-2-1.0.0-arm64-darwin-23\n\
         \x20 racc (>= 1.0)\n",
    );
    assert_eq!(graph.get("logger"), Some(&vec!["prism".to_owned()]));
    assert_eq!(
        graph.get("racc"),
        Some(&vec!["foo-2".to_owned(), "nokogiri".to_owned()])
    );
}
