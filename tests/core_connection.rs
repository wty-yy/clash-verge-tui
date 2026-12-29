mod support;
use clash_verge_tui::{
    core::{Command, CoreClient, CoreEvent, LogEvent, Worker},
    subscriptions::{self, Source},
    workspace::{self, WorkspaceCommand, WorkspaceContext},
};
use serde_json::json;
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use support::*;

#[tokio::test]
async fn authenticated_reads_encoded_actions_and_sanitized_runtime_config() {
    let server = Server::new(|req| {
        if req.path.starts_with("/api/") {
            (204, String::new())
        } else {
            (200, response(&req.path).to_string())
        }
    });
    let client = CoreClient::new(&server.url, "test-secret".into()).unwrap();
    let snapshot = client.snapshot().await.unwrap();
    assert_eq!(snapshot.version, "test-mihomo");
    assert!(snapshot.config.get("secret").is_none());
    assert!(snapshot.config.get("authentication").is_none());
    let client = CoreClient::new(&(server.url.clone() + "/api"), "test-secret".into()).unwrap();
    for command in [
        Command::Select {
            group: "Main / #?".into(),
            node: "Second".into(),
        },
        Command::Mode("global".into()),
        Command::Close(Some("uuid-connection".into())),
        Command::Close(None),
        Command::DisableRule {
            index: 7,
            disabled: true,
        },
        Command::Patch(json!({"ipv6":true})),
        Command::Reload("mode: rule".into()),
    ] {
        client.execute(&command).await.unwrap();
    }
    let requests = server.requests.lock().unwrap();
    assert!(requests.iter().all(|r| r
        .headers
        .to_lowercase()
        .contains("authorization: bearer test-secret")));
    let selection = requests
        .iter()
        .find(|r| r.method == "PUT" && r.path.contains("proxies/"))
        .unwrap();
    assert_eq!(selection.path, "/api/proxies/Main%20%2F%20%23%3F");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&selection.body).unwrap(),
        json!({"name":"Second"})
    );
    assert!(requests
        .iter()
        .any(|r| r.path == "/api/configs?force=true" && r.body.contains("mode: rule")));
    assert!(requests
        .iter()
        .any(|r| r.path == "/api/rules/disable" && r.body == "{\"7\":true}"));
}
#[tokio::test]
async fn errors_do_not_expose_response_contents_or_credentials() {
    let server = Server::new(|_| (401, "DO-NOT-LEAK-RESPONSE".into()));
    let client = CoreClient::new(&server.url, "DO-NOT-LEAK-KEY".into()).unwrap();
    let error = client.snapshot().await.unwrap_err().to_string();
    assert!(error.contains("401"));
    assert!(!error.contains("DO-NOT-LEAK"));
    assert!(CoreClient::new("http://user:password@localhost:1", String::new()).is_err());
    assert!(CoreClient::new("file:///tmp/config", String::new()).is_err());
}
#[test]
fn worker_receives_live_events_recovers_and_stops_without_waiting_for_streams() {
    let fail = Arc::new(AtomicBool::new(true));
    let flag = fail.clone();
    let server = Server::new(move |req| {
        if flag.load(Ordering::Relaxed) {
            return (503, String::new());
        }
        if req.path.starts_with("/logs") {
            (
                200,
                "{\"type\":\"warning\",\"payload\":\"fixture log\"}\n".into(),
            )
        } else {
            (200, response(&req.path).to_string())
        }
    });
    let worker = Worker::spawn(CoreClient::new(&server.url, String::new()).unwrap()).unwrap();
    assert!(matches!(
        worker.events.recv_timeout(Duration::from_secs(3)).unwrap(),
        CoreEvent::Offline(_)
    ));
    fail.store(false, Ordering::Relaxed);
    assert!(matches!(
        worker.events.recv_timeout(Duration::from_secs(3)).unwrap(),
        CoreEvent::Snapshot(_)
    ));
    let start = Instant::now();
    let mut saw_log = false;
    while start.elapsed() < Duration::from_secs(4) {
        if matches!(
            worker.logs.recv_timeout(Duration::from_secs(1)),
            Ok(LogEvent::Entry { .. })
        ) {
            saw_log = true;
            break;
        }
    }
    assert!(saw_log);
    let start = Instant::now();
    drop(worker);
    assert!(start.elapsed() < Duration::from_secs(1));
}
#[tokio::test]
async fn subscriptions_validate_before_replacing_cached_content() {
    let fail = Arc::new(AtomicBool::new(false));
    let flag = fail.clone();
    let server = Server::new(move |_| {
        if flag.load(Ordering::Relaxed) {
            (403, "secret-response".into())
        } else {
            (200, YAML.into())
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let source = Source {
        name: "fixture".into(),
        url: format!("{}/private-token", server.url),
        proxy: None,
    };
    let stored = subscriptions::download(&source, dir.path(), 0)
        .await
        .unwrap();
    assert_eq!(stored.proxies, 1);
    assert_eq!(std::fs::read_to_string(&stored.file).unwrap(), YAML);
    fail.store(true, Ordering::Relaxed);
    let error = subscriptions::download(&source, dir.path(), 0)
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("403"));
    assert!(!error.contains("private-token"));
    assert!(!error.contains("secret-response"));
    assert_eq!(std::fs::read_to_string(&stored.file).unwrap(), YAML);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(stored.file).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    assert!(subscriptions::parse_config("<html>challenge</html>").is_err());
    assert!(subscriptions::parse_config("mode: rule").is_err());
}
#[test]
fn managed_configuration_is_loopback_only_and_rewrites_provider_paths() {
    let source=format!("{YAML}mixed-port: 7897\nallow-lan: true\nexternal-controller: 0.0.0.0:9090\ntun:\n  enable: true\nlisteners: [untrusted]\ntunnels: [untrusted]\nrule-providers:\n  fixture:\n    type: http\n    path: /tmp/outside.yaml\n    url: https://example.com/rules\ndns:\n  enable: true\n  listen: 0.0.0.0:53\n");
    let result =
        subscriptions::normalized_config(&source, "127.0.0.1:19097", "fixture-secret", 17897)
            .unwrap();
    let config: serde_yaml_ng::Value = serde_yaml_ng::from_str(&result).unwrap();
    assert_eq!(config["mixed-port"].as_u64(), Some(17897));
    assert_eq!(config["allow-lan"].as_bool(), Some(false));
    assert_eq!(config["tun"]["enable"].as_bool(), Some(false));
    assert_eq!(config["bind-address"].as_str(), Some("127.0.0.1"));
    assert!(config.get("listeners").is_none());
    assert!(config.get("tunnels").is_none());
    assert!(config["dns"].get("listen").is_none());
    let path = config["rule-providers"]["fixture"]["path"]
        .as_str()
        .unwrap();
    assert!(path.starts_with("providers/rule-providers-") && path.ends_with(".yaml"));
    assert!(!path.contains(".."));
    assert_eq!(
        config["rules"],
        serde_yaml_ng::from_str::<serde_yaml_ng::Value>(YAML).unwrap()["rules"]
    );
}

#[tokio::test]
async fn explicit_subscription_proxy_routes_download_without_direct_dns() {
    let proxy = Server::new(|_| (200, YAML.into()));
    let dir = tempfile::tempdir().unwrap();
    let source = Source {
        name: "proxied fixture".into(),
        url: "http://unresolvable.invalid/subscription".into(),
        proxy: Some(proxy.url.clone()),
    };
    let profile = subscriptions::download(&source, dir.path(), 0)
        .await
        .unwrap();
    assert_eq!(profile.proxies, 1);
    assert_eq!(proxy.requests.lock().unwrap()[0].path, source.url);
    assert_eq!(profile.proxy, Some(proxy.url.clone()));
}

#[tokio::test]
async fn subscription_fetch_tries_direct_first_then_falls_back_to_proxy() {
    // 1. Direct succeeds even if the fallback proxy is dead.
    let direct = Server::new(|_| (200, YAML.into()));
    let source = Source {
        name: "direct-first".into(),
        url: format!("{}/sub.yaml", direct.url),
        proxy: None,
    };
    let fetched = subscriptions::fetch_with_fallback(&source, Some("http://127.0.0.1:1"))
        .await
        .unwrap();
    assert_eq!(fetched.content, YAML);

    // 2. Unreachable direct URL falls back to the working proxy.
    let proxy = Server::new(|_| (200, YAML.into()));
    let unreachable = Source {
        name: "fallback-proxy".into(),
        url: "http://unresolvable.invalid/sub.yaml".into(),
        proxy: None,
    };
    let fetched = subscriptions::fetch_with_fallback(&unreachable, Some(&proxy.url))
        .await
        .unwrap();
    assert_eq!(fetched.content, YAML);
    assert_eq!(proxy.requests.lock().unwrap()[0].path, unreachable.url);

    // 3. Direct non-YAML / HTTP error also falls back to proxy.
    let broken_direct = Server::new(|_| (502, "bad gateway".into()));
    let hijacked = Source {
        name: "fallback-on-http-error".into(),
        url: format!("{}/sub.yaml", broken_direct.url),
        proxy: None,
    };
    let fetched = subscriptions::fetch_with_fallback(&hijacked, Some(&proxy.url))
        .await
        .unwrap();
    assert_eq!(fetched.content, YAML);
    assert_eq!(proxy.requests.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn profile_link_fetch_returns_the_complete_validated_yaml_without_writing_a_file() {
    let server = Server::new(|request| {
        if request.path == "/profile.yaml" {
            (200, YAML.into())
        } else {
            (404, String::new())
        }
    });
    let source = Source {
        name: String::new(),
        url: format!("{}/profile.yaml", server.url),
        proxy: None,
    };
    let fetched = subscriptions::fetch(&source).await.unwrap();
    assert_eq!(fetched.content, YAML);
    assert_eq!(fetched.proxies, 1);
    assert_eq!(fetched.groups, 1);
}

#[test]
fn worker_imports_profile_links_without_blocking_the_ui_thread() {
    let server = Server::new(|request| {
        if request.path == "/profile.yaml" {
            (200, YAML.into())
        } else {
            (200, response(&request.path).to_string())
        }
    });
    let client = CoreClient::new(&server.url, String::new()).unwrap();
    let worker = Worker::spawn(client).unwrap();
    worker
        .send(Command::ImportProfile {
            request: 42,
            url: format!("{}/profile.yaml", server.url),
            proxy: None,
        })
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let event = worker
            .events
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap();
        if let CoreEvent::ProfileImported { request, result } = event {
            let fetched = result.unwrap();
            assert_eq!(request, 42);
            assert_eq!(fetched.content, YAML);
            break;
        }
    }
}

#[test]
fn worker_marks_tun_workspace_changes_for_a_core_restart() {
    let server = Server::new(|request| (200, response(&request.path).to_string()));
    let dir = tempfile::tempdir().unwrap();
    workspace::initialize(dir.path()).unwrap();
    let context = WorkspaceContext {
        dir: dir.path().into(),
        binary: "/bin/true".into(),
        controller: "127.0.0.1:19097".into(),
        secret: "fixture-secret".into(),
        port: 17897,
    };
    let worker = Worker::spawn_with_workspace(
        CoreClient::new(&server.url, String::new()).unwrap(),
        Some(context),
    )
    .unwrap();
    worker
        .send(Command::Workspace(WorkspaceCommand::Settings(
            BTreeMap::from([
                ("tun".into(), "关闭".into()),
                ("tun_device".into(), "cvtun0".into()),
            ]),
        )))
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut restart = false;
    while Instant::now() < deadline {
        match worker
            .events
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap()
        {
            CoreEvent::WorkspaceRestart(_) => restart = true,
            CoreEvent::Completed(Ok(())) => break,
            _ => {}
        }
    }
    assert!(restart);
}

#[tokio::test]
async fn partial_import_preserves_successes_and_returns_each_failure() {
    let server = Server::new(|req| {
        if req.path == "/valid" {
            (200, YAML.into())
        } else {
            (403, String::new())
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join("sources.json");
    std::fs::write(&manifest, serde_json::to_vec(&json!([{"name":"one","url":format!("{}/valid",server.url)},{"name":"two","url":format!("{}/blocked",server.url)}])).unwrap()).unwrap();
    let result = subscriptions::import_file(&manifest, dir.path(), None)
        .await
        .unwrap();
    assert!(result[0].result.is_ok());
    assert!(result[1].result.is_err());
    let profiles = subscriptions::load_profiles(dir.path()).unwrap();
    assert_eq!(profiles.len(), 1);
    assert_eq!(profiles[0].name, "one");
}

#[tokio::test]
async fn maintenance_actions_use_expected_core_routes() {
    let server = Server::new(|_| (204, String::new()));
    let client = CoreClient::new(&server.url, "fixture".into()).unwrap();
    client
        .execute(&Command::Upgrade {
            kind: "geo".into(),
            channel: None,
        })
        .await
        .unwrap();
    client
        .execute(&Command::Upgrade {
            kind: "ui".into(),
            channel: None,
        })
        .await
        .unwrap();
    client
        .execute(&Command::Upgrade {
            kind: "core".into(),
            channel: Some("alpha".into()),
        })
        .await
        .unwrap();
    client
        .execute(&Command::Unfix("auto / group".into()))
        .await
        .unwrap();
    let req = server.requests.lock().unwrap();
    assert!(req
        .iter()
        .any(|r| r.method == "POST" && r.path == "/upgrade/geo"));
    assert!(req
        .iter()
        .any(|r| r.method == "POST" && r.path == "/upgrade/ui"));
    assert!(req.iter().any(|r| r.path == "/upgrade?channel=alpha"));
    assert!(req
        .iter()
        .any(|r| r.method == "DELETE" && r.path == "/proxies/auto%20%2F%20group"));
}

#[test]
fn provider_caches_follow_their_source_instead_of_subscription_order() {
    fn paths(source: &str) -> serde_yaml_ng::Value {
        let full = format!("{YAML}{source}");
        serde_yaml_ng::from_str(
            &subscriptions::normalized_config(&full, "127.0.0.1:19097", "fixture", 17897).unwrap(),
        )
        .unwrap()
    }
    let first = paths("rule-providers:\n  domestic: {type: http, behavior: domain, format: mrs, url: 'https://example.com/cn.mrs'}\n  foreign: {type: http, behavior: domain, format: mrs, url: 'https://example.com/foreign.mrs'}");
    let reordered = paths("rule-providers:\n  foreign: {type: http, behavior: domain, format: mrs, url: 'https://example.com/foreign.mrs'}\n  domestic: {type: http, behavior: domain, format: mrs, url: 'https://example.com/cn.mrs'}");
    for key in ["domestic", "foreign"] {
        assert_eq!(
            first["rule-providers"][key]["path"],
            reordered["rule-providers"][key]["path"]
        );
    }
    let changed = paths("rule-providers:\n  domestic: {type: http, behavior: domain, format: mrs, url: 'https://example.com/foreign.mrs'}");
    assert_ne!(
        first["rule-providers"]["domestic"]["path"],
        changed["rule-providers"]["domestic"]["path"]
    );
}

#[tokio::test]
async fn delay_command_tests_nested_url_test_groups_and_tolerates_partial_timeout() {
    let server = Server::new(|req| {
        if req.path == "/proxies" {
            (
                200,
                json!({
                    "proxies": {
                        "PROXY": {"type": "Selector", "all": ["Alpha", "Beta", "DIRECT"], "now": "Alpha"},
                        "Alpha": {
                            "type": "URLTest",
                            "hidden": true,
                            "all": ["Alpha-Best", "Alpha-Backup"],
                            "now": "Alpha-Best",
                            "testUrl": "https://example.invalid/generate_204"
                        },
                        "Beta": {
                            "type": "URLTest",
                            "hidden": true,
                            "all": ["Beta-Best"],
                            "now": "Beta-Best"
                        },
                        "Alpha-Best": {"type": "VMess"},
                        "Alpha-Backup": {"type": "VMess"},
                        "Beta-Best": {"type": "VMess"},
                        "DIRECT": {"type": "Direct"}
                    }
                })
                .to_string(),
            )
        } else if req.path.starts_with("/group/Beta/delay") {
            (
                504,
                "{\"message\":\"get delay: all proxies timeout\"}".into(),
            )
        } else if req.path.starts_with("/group/") && req.path.contains("/delay") {
            (200, "{\"Alpha-Backup\":25}".into())
        } else {
            (404, String::new())
        }
    });
    let client = CoreClient::new(&server.url, "test-secret".into()).unwrap();
    client
        .execute(&Command::Delay {
            group: "PROXY".into(),
            url: "https://example.invalid/204".into(),
            timeout: 2000,
        })
        .await
        .unwrap();
    let paths: Vec<String> = server
        .requests
        .lock()
        .unwrap()
        .iter()
        .map(|r| r.path.clone())
        .collect();
    let alpha = paths
        .iter()
        .position(|p| p.starts_with("/group/Alpha/delay?"))
        .expect("nested Alpha URLTest group tested");
    let beta = paths
        .iter()
        .position(|p| p.starts_with("/group/Beta/delay?"))
        .expect("nested Beta URLTest group tested");
    let proxy = paths
        .iter()
        .position(|p| p.starts_with("/group/PROXY/delay?"))
        .expect("parent PROXY group tested");
    assert!(alpha < proxy && beta < proxy, "{paths:?}");
}

#[test]
fn worker_keeps_snapshots_and_profile_imports_non_blocking_during_slow_delay() {
    let server = Server::new(|req| {
        if req.path.starts_with("/group/Main/delay") {
            std::thread::sleep(Duration::from_millis(700));
            (200, "{\"First\":42}".into())
        } else if req.path == "/profile.yaml" {
            (200, YAML.into())
        } else {
            (200, response(&req.path).to_string())
        }
    });
    let worker = Worker::spawn(CoreClient::new(&server.url, String::new()).unwrap()).unwrap();
    // Drain initial startup snapshot.
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if matches!(
            worker
                .events
                .recv_timeout(deadline.saturating_duration_since(Instant::now())),
            Ok(CoreEvent::Snapshot(_))
        ) {
            break;
        }
    }
    worker
        .send(Command::Delay {
            group: "Main".into(),
            url: "https://example.invalid/204".into(),
            timeout: 1000,
        })
        .unwrap();
    worker
        .send(Command::ImportProfile {
            request: 99,
            url: format!("{}/profile.yaml", server.url),
            proxy: None,
        })
        .unwrap();
    let mut imported_before_complete = false;
    let mut completed = false;
    let deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline {
        match worker
            .events
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap()
        {
            CoreEvent::ProfileImported { request: 99, .. } => {
                imported_before_complete = !completed;
            }
            CoreEvent::Completed(Ok(())) => {
                completed = true;
                break;
            }
            _ => {}
        }
    }
    assert!(completed);
    assert!(
        imported_before_complete,
        "ImportProfile should finish without waiting for an in-flight Delay command"
    );
}

#[test]
fn worker_drops_stale_periodic_snapshot_that_finishes_after_mutation() {
    use std::sync::atomic::AtomicUsize;
    let selected = Arc::new(AtomicBool::new(false));
    let version_calls = Arc::new(AtomicUsize::new(0));
    let selected_srv = selected.clone();
    let version_srv = version_calls.clone();
    let server = Server::new(move |req| {
        if req.method == "PUT" && req.path.starts_with("/proxies/") {
            selected_srv.store(true, Ordering::SeqCst);
            (204, String::new())
        } else if req.path == "/version" {
            let n = version_srv.fetch_add(1, Ordering::SeqCst);
            if n == 0 {
                // Delay the initial periodic snapshot so it finishes after Select completes.
                std::thread::sleep(Duration::from_millis(450));
                (200, "{\"version\":\"stale\"}".into())
            } else {
                (200, "{\"version\":\"fresh\"}".into())
            }
        } else {
            (200, response(&req.path).to_string())
        }
    });
    let worker = Worker::spawn(CoreClient::new(&server.url, String::new()).unwrap()).unwrap();
    // Wait briefly until the initial periodic snapshot hits /version.
    let wait_start = Instant::now();
    while version_calls.load(Ordering::SeqCst) == 0 && wait_start.elapsed() < Duration::from_secs(2)
    {
        std::thread::sleep(Duration::from_millis(10));
    }
    worker
        .send(Command::Select {
            group: "Main".into(),
            node: "Second".into(),
        })
        .unwrap();
    let mut versions = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut completed = false;
    while Instant::now() < deadline {
        match worker.events.recv_timeout(Duration::from_millis(150)) {
            Ok(CoreEvent::Snapshot(snap)) => versions.push(snap.version),
            Ok(CoreEvent::Completed(Ok(()))) => completed = true,
            Err(_) if completed && Instant::now() > wait_start + Duration::from_millis(650) => {
                break;
            }
            _ => {}
        }
    }
    assert!(completed);
    assert!(selected.load(Ordering::SeqCst));
    assert!(
        versions.iter().any(|v| v == "fresh"),
        "expected post-mutation snapshot: {versions:?}"
    );
    assert!(
        !versions.iter().any(|v| v == "stale"),
        "stale periodic snapshot must not overwrite post-mutation state: {versions:?}"
    );
}
