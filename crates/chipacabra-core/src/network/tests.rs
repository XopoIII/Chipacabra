use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::{
    Network, NetworkConfig, agent_with_proxy, join_url, proxy_from_url, proxy_summary_from,
};
use crate::cache::{self, HttpCacheEntry};
use crate::providers::github::client::GithubClient;

struct MockServer {
    address: String,
    requests: Arc<Mutex<Vec<String>>>,
    thread: JoinHandle<()>,
}

impl MockServer {
    fn start(responses: Vec<(u16, &'static str)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("test listener binds");
        let address = listener.local_addr().expect("listener address").to_string();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let captured = Arc::clone(&requests);
        let thread = thread::spawn(move || {
            for (status, body) in responses {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buffer = [0u8; 16 * 1024];
                let read = stream.read(&mut buffer).unwrap_or(0);
                captured
                    .lock()
                    .expect("requests lock")
                    .push(String::from_utf8_lossy(&buffer[..read]).into_owned());
                let reason = match status {
                    200 => "OK",
                    500 => "Internal Server Error",
                    _ => "Error",
                };
                let response = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();
            }
        });
        Self {
            address,
            requests,
            thread,
        }
    }

    fn base(&self) -> String {
        format!("http://{}", self.address)
    }

    fn requests(&self) -> Vec<String> {
        self.requests.lock().expect("requests lock").clone()
    }

    fn join(self) {
        self.thread.join().expect("mock server thread");
    }
}

#[test]
fn resolves_defaults_and_overrides() {
    let network = Network::resolve(&NetworkConfig::default()).expect("defaults");
    assert_eq!(network.github_api(), "https://api.github.com");
    assert_eq!(
        network.github_url("repos/a/b"),
        "https://api.github.com/repos/a/b"
    );
    assert_eq!(
        network.cargo_crate_url("ripgrep"),
        "https://crates.io/api/v1/crates/ripgrep"
    );
    assert_eq!(
        network.go_latest_url("golang.org/x/tools"),
        "https://proxy.golang.org/golang.org/x/tools/@latest"
    );
    assert_eq!(
        network.pypi_json_url("black"),
        "https://pypi.org/pypi/black/json"
    );
    assert_eq!(network.npm_env(), Vec::<(&str, &str)>::new());
    assert_eq!(network.pip_env(), Vec::<(&str, &str)>::new());
    assert_eq!(network.go_env(), Vec::<(&str, &str)>::new());

    let config = NetworkConfig {
        github_api: Some("https://github.example.com/api/v3/".to_owned()),
        npm_registry: Some("https://registry.example.com/".to_owned()),
        pip_index: Some("https://pypi.example.com/simple/".to_owned()),
        pypi_json: Some("https://pypi.example.com/pypi".to_owned()),
        cargo_registry: Some("https://crates.example.com/api/v1".to_owned()),
        go_proxy: Some("https://goproxy.example.com".to_owned()),
        osv_api: Some("https://osv.example.com/".to_owned()),
    };
    let network = Network::resolve(&config).expect("overrides");
    assert_eq!(
        network.github_url("repos/a/b"),
        "https://github.example.com/api/v3/repos/a/b"
    );
    assert_eq!(
        network.cargo_crate_url("demo"),
        "https://crates.example.com/api/v1/crates/demo"
    );
    assert_eq!(
        network.pypi_json_url("demo"),
        "https://pypi.example.com/pypi/demo/json"
    );
    assert_eq!(
        network.npm_env(),
        vec![("npm_config_registry", "https://registry.example.com")]
    );
    assert_eq!(
        network.pip_env(),
        vec![("PIP_INDEX_URL", "https://pypi.example.com/simple")]
    );
    assert_eq!(
        network.go_env(),
        vec![("GOPROXY", "https://goproxy.example.com")]
    );
    assert_eq!(
        join_url("https://host/api/", "/path"),
        "https://host/api/path"
    );
}

#[test]
fn rejects_invalid_or_insecure_endpoints() {
    for (value, expected) in [
        ("", "empty"),
        ("ftp://mirror.example.com", "https://"),
        ("https://bad host", "whitespace"),
        ("https://mirror.example.com?x=1", "query"),
        ("https://user:pass@mirror.example.com", "credentials"),
        ("http://mirror.example.com", "localhost"),
        ("https:///missing-host", "host"),
    ] {
        let config = NetworkConfig {
            npm_registry: Some(value.to_owned()),
            ..NetworkConfig::default()
        };
        let error = Network::resolve(&config).expect_err("invalid endpoint fails");
        assert!(
            error.to_string().contains(expected),
            "expected {expected:?} in {error}"
        );
        assert!(error.to_string().contains("network.npm_registry"));
    }
    for value in [
        "http://localhost:8080",
        "http://127.0.0.1:8080/path/",
        "http://[::1]:9000",
    ] {
        let config = NetworkConfig {
            npm_registry: Some(value.to_owned()),
            ..NetworkConfig::default()
        };
        assert!(
            Network::resolve(&config).is_ok(),
            "{value} should be allowed"
        );
    }
}

#[test]
fn profile_load_rejects_invalid_network_endpoint() {
    let dir = std::env::temp_dir().join(format!("chipacabra-network-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("apps.toml");
    std::fs::write(
        &path,
        "[network]\ngithub_api = \"http://example.com/api\"\n",
    )
    .expect("profile writes");
    let error = crate::config::Profile::load(&path).expect_err("invalid network fails");
    assert!(error.to_string().contains("network.github_api"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn merged_profile_preserves_network_overrides_and_records_dropin_conflicts() {
    let dir = std::env::temp_dir().join(format!("chipacabra-network-merge-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("apps.d")).expect("dropin dir");
    let main = dir.join("apps.toml");
    let dropin = dir.join("apps.d").join("10-mirrors.toml");
    std::fs::write(
        &main,
        "[network]\ngithub_api = \"https://github.main.example/api/v3\"\nosv_api = \"https://osv.main.example\"\n",
    )
    .expect("main writes");
    std::fs::write(
        &dropin,
        "[network]\ngithub_api = \"https://github.dropin.example/api/v3\"\nnpm_registry = \"https://npm.dropin.example\"\npip_index = \"https://pypi.dropin.example/simple\"\npypi_json = \"https://pypi.dropin.example/pypi\"\ncargo_registry = \"https://crates.dropin.example/api/v1\"\ngo_proxy = \"https://goproxy.dropin.example\"\n",
    )
    .expect("dropin writes");
    let (profile, diagnostics) =
        crate::config::Profile::load_with_diagnostics(&main).expect("merged loads");
    assert_eq!(
        profile.network.github_api.as_deref(),
        Some("https://github.main.example/api/v3")
    );
    assert_eq!(
        profile.network.osv_api.as_deref(),
        Some("https://osv.main.example")
    );
    assert_eq!(
        profile.network.npm_registry.as_deref(),
        Some("https://npm.dropin.example")
    );
    assert_eq!(
        profile.network.pip_index.as_deref(),
        Some("https://pypi.dropin.example/simple")
    );
    assert_eq!(
        profile.network.pypi_json.as_deref(),
        Some("https://pypi.dropin.example/pypi")
    );
    assert_eq!(
        profile.network.cargo_registry.as_deref(),
        Some("https://crates.dropin.example/api/v1")
    );
    assert_eq!(
        profile.network.go_proxy.as_deref(),
        Some("https://goproxy.dropin.example")
    );
    assert_eq!(diagnostics.conflicts.len(), 1);
    assert_eq!(diagnostics.conflicts[0].target, "network.github_api");
    assert_eq!(diagnostics.conflicts[0].kept, main);
    assert_eq!(diagnostics.conflicts[0].ignored, dropin);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn summarizes_proxy_environment_and_masks_credentials() {
    let env = env_lookup(&[
        ("HTTPS_PROXY", "http://user:secret@proxy.example.com:8080"),
        ("NO_PROXY", "localhost,.internal"),
    ]);
    let summary = proxy_summary_from(&env, None);
    assert!(summary.contains("HTTPS_PROXY=http://***@proxy.example.com:8080"));
    assert!(summary.contains("NO_PROXY=localhost,.internal"));
    assert!(!summary.contains("secret"));

    let empty = env_lookup(&[]);
    let direct = proxy_summary_from(&empty, Some("127.0.0.1:3128"));
    assert_eq!(direct, "system=127.0.0.1:3128");
    let none = proxy_summary_from(&empty, None);
    assert_eq!(none, "none (direct connections)");
}

fn env_lookup(entries: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> + use<> {
    let entries: Vec<(String, String)> = entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    move |name| {
        entries
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    }
}

#[test]
fn mirror_endpoints_route_cargo_go_and_pipx_requests() {
    let cargo_server = MockServer::start(vec![(
        200,
        r#"{"crate":{"max_stable_version":"2.0.0","max_version":"2.0.0"}}"#,
    )]);
    let cargo_network = Network::resolve(&NetworkConfig {
        cargo_registry: Some(format!("{}/api/v1", cargo_server.base())),
        ..NetworkConfig::default()
    })
    .expect("cargo network");
    let install = crate::ecosystems::cargo::CrateInstall {
        name: "demo".to_owned(),
        version: "1.0.0".to_owned(),
        source: None,
        features: Vec::new(),
        bins: Vec::new(),
        all_features: false,
        no_default_features: false,
    };
    let checked = crate::ecosystems::cargo::check_installs_with(vec![install], &cargo_network);
    assert_eq!(checked.updates.len(), 1);
    assert_eq!(checked.updates[0].available, "2.0.0");
    let requests = cargo_server.requests();
    assert!(
        requests[0].starts_with("GET /api/v1/crates/demo "),
        "unexpected cargo request: {}",
        requests[0]
    );
    cargo_server.join();

    let go_server = MockServer::start(vec![(200, r#"{"Version":"v1.2.0"}"#)]);
    let go_network = Network::resolve(&NetworkConfig {
        go_proxy: Some(format!("{}/goproxy", go_server.base())),
        ..NetworkConfig::default()
    })
    .expect("go network");
    let tool = crate::ecosystems::go::GoTool {
        name: "tool".to_owned(),
        module: "example.com/tool".to_owned(),
        package_path: "example.com/tool".to_owned(),
        version: "v1.0.0".to_owned(),
        path: std::path::PathBuf::from("/tmp/tool"),
    };
    let checked = crate::ecosystems::go::check_tools_with(vec![tool], &go_network);
    assert_eq!(checked.updates.len(), 1);
    assert_eq!(checked.updates[0].available, "v1.2.0");
    let requests = go_server.requests();
    assert!(
        requests[0].starts_with("GET /goproxy/example.com/tool/@latest "),
        "unexpected go request: {}",
        requests[0]
    );
    go_server.join();

    let pipx_server = MockServer::start(vec![(200, r#"{"info":{"version":"3.0.0"}}"#)]);
    let pipx_network = Network::resolve(&NetworkConfig {
        pypi_json: Some(format!("{}/pypi", pipx_server.base())),
        ..NetworkConfig::default()
    })
    .expect("pipx network");
    let app = crate::ecosystems::pipx::PipxApp {
        app: "demo".to_owned(),
        package: "demo".to_owned(),
        version: "1.0.0".to_owned(),
    };
    let checked = crate::ecosystems::pipx::check_apps_with_network(vec![app], &pipx_network);
    assert_eq!(checked.updates.len(), 1);
    assert_eq!(checked.updates[0].available, "3.0.0");
    let requests = pipx_server.requests();
    assert!(
        requests[0].starts_with("GET /pypi/demo/json "),
        "unexpected pipx request: {}",
        requests[0]
    );
    pipx_server.join();
}

#[test]
fn github_client_uses_mirror_and_falls_back_to_cache_on_server_error() {
    let server = MockServer::start(vec![
        (
            200,
            r#"{"full_name":"owner/repo","stargazers_count":3,"archived":false,"fork":false}"#,
        ),
        (500, r#"{"message":"temporary outage"}"#),
    ]);
    let network = Network::resolve(&NetworkConfig {
        github_api: Some(format!("{}/api/v3", server.base())),
        ..NetworkConfig::default()
    })
    .expect("github network");
    let cache_dir =
        std::env::temp_dir().join(format!("chipacabra-network-cache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache_dir);
    let client = GithubClient::with_api_base(cache_dir.clone(), None, network.github_api());
    let repo = client.repo("owner/repo").expect("mirror repo");
    assert_eq!(repo.full_name, "owner/repo");
    assert_eq!(repo.stars, 3);
    let requests = server.requests();
    assert!(
        requests[0].starts_with("GET /api/v3/repos/owner/repo "),
        "unexpected github request: {}",
        requests[0]
    );
    assert!(
        requests[0]
            .to_ascii_lowercase()
            .contains("user-agent: chipacabra")
    );

    // Seed a cache entry explicitly with an ETag, then fail the mirror with 500.
    let cache_path = cache_dir.join("github").join("owner__repo--repo.json");
    cache::store(
        &cache_path,
        &HttpCacheEntry {
            etag: Some("\"cached-etag\"".to_owned()),
            body:
                r#"{"full_name":"owner/repo","stargazers_count":7,"archived":false,"fork":false}"#
                    .to_owned(),
        },
    )
    .expect("cache writes");
    let cached = client.repo("owner/repo").expect("stale cache fallback");
    assert_eq!(cached.stars, 7);
    let requests = server.requests();
    let retry = requests[1].to_ascii_lowercase();
    assert!(retry.starts_with("get /api/v3/repos/owner/repo "));
    assert!(retry.contains("if-none-match: \"cached-etag\""));
    server.join();
    let _ = std::fs::remove_dir_all(cache_dir);
}

#[test]
fn proxy_agent_routes_plain_http_requests_through_proxy() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("proxy listener binds");
    let address = listener.local_addr().expect("proxy address").to_string();
    let captured = Arc::new(Mutex::new(Vec::new()));
    let captured_thread = Arc::clone(&captured);
    let thread = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("proxy accepts");
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let connect = read_http_head(&mut stream);
        captured_thread.lock().expect("capture lock").push(connect);
        stream
            .write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
            .expect("connect response writes");
        let inner = read_http_head(&mut stream);
        captured_thread.lock().expect("capture lock").push(inner);
        let body = r#"{"ok":true}"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    });
    let agent = agent_with_proxy(
        Duration::from_secs(5),
        proxy_from_url(&format!("http://{address}")),
    );
    let mut response = agent
        .get("http://upstream.invalid/installer.json")
        .call()
        .expect("proxy request succeeds");
    assert_eq!(response.status().as_u16(), 200);
    let body = response.body_mut().read_to_string().expect("body reads");
    assert!(body.contains("ok"));
    thread.join().expect("proxy thread");
    let requests = captured.lock().expect("capture lock").clone();
    assert!(
        requests[0].starts_with("CONNECT upstream.invalid:80 "),
        "unexpected connect request: {}",
        requests[0]
    );
    assert!(
        requests[1].starts_with("GET /installer.json "),
        "unexpected tunneled request: {}",
        requests[1]
    );
}

/// Reads one HTTP request head from a test socket.
fn read_http_head(stream: &mut std::net::TcpStream) -> String {
    let mut data = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        let read = stream.read(&mut buffer).unwrap_or(0);
        if read == 0 {
            break;
        }
        data.extend_from_slice(&buffer[..read]);
        if data.windows(4).any(|window| window == b"\r\n\r\n") {
            break;
        }
    }
    String::from_utf8_lossy(&data).into_owned()
}
