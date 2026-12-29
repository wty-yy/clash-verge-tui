#![cfg(target_os = "linux")]
use clash_verge_tui::{network, platform::SystemProxy};
use std::collections::BTreeMap;
#[test]
fn runtime_dns_defaults_match_the_settings_form() {
    let fields = network::default_runtime_fields();
    let settings = clash_verge_tui::settings::defaults();
    for (key, value) in &fields {
        if key != "mode" {
            assert_eq!(settings.get(key), Some(value), "{key}");
        }
    }
    let mut overrides = serde_yaml_ng::Mapping::new();
    network::apply(&mut overrides, &fields).unwrap();
    let config = serde_yaml_ng::Value::Mapping(overrides);
    assert_eq!(config["mode"], "rule");
    assert_eq!(config["unified-delay"], true);
    assert_eq!(config["dns"]["enable"], true);
    assert_eq!(config["dns"]["enhanced-mode"], "fake-ip");
    assert_eq!(config["dns"]["respect-rules"], false);
    assert_eq!(config["dns"]["fallback-filter"]["geoip"], false);
    assert_eq!(
        config["dns"]["nameserver"][0],
        "https://223.5.5.5/dns-query"
    );
    assert_eq!(
        config["dns"]["nameserver"][1],
        "https://1.12.12.12/dns-query"
    );
    assert_eq!(
        config["dns"]["proxy-server-nameserver"][0],
        "https://223.5.5.5/dns-query"
    );
}

#[test]
fn geodata_source_switches_between_mirror_and_mihomo_defaults() {
    let mut overrides = serde_yaml_ng::Mapping::new();
    network::apply(
        &mut overrides,
        &BTreeMap::from([("geo_source".into(), "镜像".into())]),
    )
    .unwrap();
    let config = serde_yaml_ng::Value::Mapping(overrides.clone());
    assert_eq!(
        config["geox-url"]["mmdb"],
        "https://clash-verge-tui.wty-yy.top/geodata/geoip.metadb"
    );
    network::apply(
        &mut overrides,
        &BTreeMap::from([("geo_source".into(), "MetaCubeX".into())]),
    )
    .unwrap();
    let config = serde_yaml_ng::Value::Mapping(overrides);
    assert!(config.get("geox-url").is_none());
}

#[test]
fn network_values_produce_typed_nested_config_and_validate_ports() {
    let mut patch = serde_yaml_ng::Mapping::new();
    network::apply(
        &mut patch,
        &BTreeMap::from([
            ("mixed_port".into(), "17898".into()),
            ("dns".into(), "开启".into()),
            ("nameserver".into(), "1.1.1.1,8.8.8.8".into()),
            ("dns_policy".into(), "example.com=1.1.1.1;8.8.8.8".into()),
            ("tun".into(), "开启".into()),
            ("mtu".into(), "1500".into()),
        ]),
    )
    .unwrap();
    let value = serde_yaml_ng::Value::Mapping(patch.clone());
    assert_eq!(value["mixed-port"].as_u64(), Some(17898));
    assert_eq!(value["dns"]["nameserver"].as_sequence().unwrap().len(), 2);
    assert_eq!(value["tun"]["mtu"].as_u64(), Some(1500));
    assert!(network::apply(
        &mut patch,
        &BTreeMap::from([("mixed_port".into(), "70000".into())])
    )
    .is_err());
    network::apply(&mut patch, &BTreeMap::from([("dns".into(), "关闭".into())])).unwrap();
    assert!(!patch.contains_key(serde_yaml_ng::Value::from("dns")));
}
#[tokio::test]
async fn gnome_proxy_changes_and_restore_use_an_isolated_settings_database() {
    let dir = tempfile::tempdir().unwrap();
    let proxy = SystemProxy::isolated(dir.path().join("data"), dir.path().join("gnome"));
    assert_eq!(proxy.status("127.0.0.1", 17897).await.unwrap(), "关闭");
    proxy
        .enable("127.0.0.1", 17897, "localhost;127.*", None)
        .await
        .unwrap();
    assert_eq!(proxy.status("127.0.0.1", 17897).await.unwrap(), "开启");
    proxy
        .enable(
            "127.0.0.1",
            17898,
            "localhost",
            Some("file:///tmp/test.pac"),
        )
        .await
        .unwrap();
    assert_eq!(proxy.status("127.0.0.1", 17898).await.unwrap(), "开启");
    proxy.guard().await.unwrap();
    proxy.restore_if_owned().await.unwrap();
    assert_eq!(proxy.status("127.0.0.1", 17897).await.unwrap(), "关闭");
    assert!(!dir.path().join("data/system-proxy-backup.json").exists());
}

#[tokio::test]
async fn gnome_proxy_disable_turns_off_stale_matching_proxy_without_backup_and_preserves_external()
{
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let gnome = dir.path().join("gnome");
    let proxy = SystemProxy::isolated(data.clone(), gnome.clone());

    // 1. Stale GNOME manual proxy matching our host:port with no backup file.
    proxy
        .enable("127.0.0.1", 17897, "localhost;127.*", None)
        .await
        .unwrap();
    std::fs::remove_file(data.join("system-proxy-backup.json")).unwrap();
    assert_eq!(proxy.status("127.0.0.1", 17897).await.unwrap(), "开启");
    proxy.disable("127.0.0.1", 17897).await.unwrap();
    assert_eq!(proxy.status("127.0.0.1", 17897).await.unwrap(), "关闭");

    // 2. Enabling when GNOME already pointed to our host:port, then disabling,
    // must still turn mode off rather than restoring the matching manual proxy.
    proxy
        .enable("127.0.0.1", 17897, "localhost;127.*", None)
        .await
        .unwrap();
    std::fs::remove_file(data.join("system-proxy-backup.json")).unwrap();
    proxy
        .enable("127.0.0.1", 17897, "localhost;127.*", None)
        .await
        .unwrap();
    proxy.disable("127.0.0.1", 17897).await.unwrap();
    assert_eq!(proxy.status("127.0.0.1", 17897).await.unwrap(), "关闭");

    // 3. External proxy on another port must be restored rather than cleared.
    let other = SystemProxy::isolated(dir.path().join("other"), gnome);
    other
        .enable("127.0.0.1", 18888, "localhost", None)
        .await
        .unwrap();
    assert_eq!(proxy.status("127.0.0.1", 17897).await.unwrap(), "外部代理");
    proxy
        .enable("127.0.0.1", 17897, "localhost;127.*", None)
        .await
        .unwrap();
    assert_eq!(proxy.status("127.0.0.1", 17897).await.unwrap(), "开启");
    proxy.disable("127.0.0.1", 17897).await.unwrap();
    assert_eq!(proxy.status("127.0.0.1", 17897).await.unwrap(), "外部代理");
}

#[test]
fn pac_generation_preserves_bypass_entries_and_escapes_proxy_text() {
    let script = clash_verge_tui::platform::pac_script(
        "127.0.0.1",
        17897,
        "localhost;192.168.*;*.example.test",
    );
    assert!(script.contains("192.168.*"));
    assert!(script.contains("*.example.test"));
    assert!(script.contains("PROXY 127.0.0.1:17897; DIRECT"));
}
