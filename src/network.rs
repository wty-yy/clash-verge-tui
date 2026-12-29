use anyhow::{anyhow, bail, Result};
use serde_yaml_ng::{Mapping, Value};
use std::collections::BTreeMap;

pub const DEFAULT_MIXED_PORT: u16 = 7890;
pub const DEFAULT_MIXED_PORT_TEXT: &str = "7890";
pub const TUN_SETTING_KEYS: &[&str] = &[
    "tun",
    "tun_stack",
    "tun_device",
    "auto_route",
    "strict_route",
    "auto_redirect",
    "detect_interface",
    "dns_hijack",
    "mtu",
    "exclude_route",
];

pub const RUNTIME_DEFAULTS_VERSION: &str = "2";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProxyRoute {
    Direct,
    Explicit(String),
    Environment,
}

fn has_distinct_env_proxy(fallback_proxy: Option<&str>) -> bool {
    let fallback = fallback_proxy.map(str::trim).filter(|p| !p.is_empty());
    [
        "HTTP_PROXY",
        "http_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "ALL_PROXY",
        "all_proxy",
    ]
    .iter()
    .any(|key| {
        std::env::var(key).ok().is_some_and(|value| {
            let value = value.trim();
            !value.is_empty() && Some(value) != fallback
        })
    })
}

/// Default route order: always attempt direct first (ignoring possibly stale
/// or unreachable proxy environment variables), then fall back to the running
/// local proxy and any distinct environment proxy if direct fails.
pub fn direct_then_proxy_routes(fallback_proxy: Option<&str>) -> Vec<ProxyRoute> {
    let mut routes = vec![ProxyRoute::Direct];
    if let Some(proxy) = fallback_proxy.map(str::trim).filter(|p| !p.is_empty()) {
        routes.push(ProxyRoute::Explicit(proxy.to_owned()));
    }
    if has_distinct_env_proxy(fallback_proxy) {
        routes.push(ProxyRoute::Environment);
    }
    routes
}

pub fn apply_proxy_route(
    builder: reqwest::ClientBuilder,
    route: &ProxyRoute,
    invalid_proxy_message: &str,
) -> Result<reqwest::ClientBuilder> {
    match route {
        ProxyRoute::Direct => Ok(builder.no_proxy()),
        ProxyRoute::Explicit(proxy) => Ok(builder
            .no_proxy()
            .proxy(reqwest::Proxy::all(proxy).map_err(|_| anyhow!("{invalid_proxy_message}"))?)),
        ProxyRoute::Environment => Ok(builder),
    }
}

/// Client-owned defaults applied after a subscription is parsed.
pub fn default_runtime_fields() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("mode".into(), "rule".into()),
        ("unified_delay".into(), "开启".into()),
        ("dns".into(), "开启".into()),
        ("dns_mode".into(), "fake-ip".into()),
        ("default_dns".into(), "223.5.5.5".into()),
        (
            "nameserver".into(),
            "https://223.5.5.5/dns-query,https://1.12.12.12/dns-query".into(),
        ),
        ("fallback".into(), "https://1.1.1.1/dns-query".into()),
        ("proxy_dns".into(), "https://223.5.5.5/dns-query".into()),
        ("direct_dns".into(), "https://223.5.5.5/dns-query".into()),
        ("respect_rules".into(), "关闭".into()),
        ("use_hosts".into(), "开启".into()),
        ("system_hosts".into(), "开启".into()),
        // A default fallback must not bootstrap a separate GeoIP database download.
        ("geo_filter".into(), "关闭".into()),
    ])
}

fn set(map: &mut Mapping, path: &[&str], value: Value) {
    if path.len() == 1 {
        map.insert(path[0].into(), value);
    } else {
        let child = map
            .entry(path[0].into())
            .or_insert(Value::Mapping(Mapping::new()));
        if !child.is_mapping() {
            *child = Value::Mapping(Mapping::new());
        }
        set(child.as_mapping_mut().unwrap(), &path[1..], value);
    }
}
fn list(value: &str) -> Value {
    Value::Sequence(
        value
            .split([',', ';', '\n'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string().into())
            .collect(),
    )
}
fn mapping(value: &str) -> Result<Value> {
    if value.trim().is_empty() {
        return Ok(Value::Mapping(Mapping::new()));
    }
    if let Ok(value) = serde_yaml_ng::from_str::<Value>(value) {
        if value.is_mapping() {
            return Ok(value);
        }
    }
    let mut map = Mapping::new();
    for line in value
        .split(['\n', ','])
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let (k, v) = line
            .split_once('=')
            .ok_or_else(|| anyhow!("映射需要 YAML 对象或 key=value 格式"))?;
        let value = if v.contains(';') {
            list(v)
        } else {
            Value::String(v.trim().into())
        };
        map.insert(k.trim().into(), value);
    }
    Ok(Value::Mapping(map))
}
pub fn apply(overrides: &mut Mapping, fields: &BTreeMap<String, String>) -> Result<()> {
    let dns_disabled = fields.get("dns").is_some_and(|v| v == "关闭");
    if dns_disabled {
        overrides.remove(Value::from("dns"));
    }
    for (key, value) in fields {
        if key == "controller_addr"
            && !value.is_empty()
            && value.parse::<std::net::SocketAddr>().is_err()
        {
            bail!("控制器地址必须为 IP:端口");
        }
        let (path, kind): (&[&str], u8) = match key.as_str() {
            "mode" => (&["mode"], 0),
            "allow_lan" => (&["allow-lan"], 1),
            "bind_address" => (&["bind-address"], 0),
            "interface" => (&["interface-name"], 0),
            "ipv6" => (&["ipv6"], 1),
            "unified_delay" => (&["unified-delay"], 1),
            "log_level" => (&["log-level"], 0),
            "mixed_port" => (&["mixed-port"], 2),
            "socks_port" => (&["socks-port"], 2),
            "http_port" => (&["port"], 2),
            "redir_port" => (&["redir-port"], 2),
            "tproxy_port" => (&["tproxy-port"], 2),
            "tun" => (&["tun", "enable"], 1),
            "tun_stack" => (&["tun", "stack"], 0),
            "tun_device" => (&["tun", "device"], 0),
            "auto_route" => (&["tun", "auto-route"], 1),
            "strict_route" => (&["tun", "strict-route"], 1),
            "auto_redirect" => (&["tun", "auto-redirect"], 1),
            "detect_interface" => (&["tun", "auto-detect-interface"], 1),
            "dns_hijack" => (&["tun", "dns-hijack"], 3),
            "mtu" => (&["tun", "mtu"], 2),
            "exclude_route" => (&["tun", "route-exclude-address"], 3),
            "dns" => (&["dns", "enable"], 1),
            "dns_listen" => (&["dns", "listen"], 0),
            "dns_mode" => (&["dns", "enhanced-mode"], 0),
            "fake_range" => (&["dns", "fake-ip-range"], 0),
            "fake_range6" => (&["dns", "fake-ip-range6"], 0),
            "fake_filter_mode" => (&["dns", "fake-ip-filter-mode"], 0),
            "dns_ipv6" => (&["dns", "ipv6"], 1),
            "prefer_h3" => (&["dns", "prefer-h3"], 1),
            "respect_rules" => (&["dns", "respect-rules"], 1),
            "use_hosts" => (&["dns", "use-hosts"], 1),
            "system_hosts" => (&["dns", "use-system-hosts"], 1),
            "default_dns" => (&["dns", "default-nameserver"], 3),
            "nameserver" => (&["dns", "nameserver"], 3),
            "fallback" => (&["dns", "fallback"], 3),
            "proxy_dns" => (&["dns", "proxy-server-nameserver"], 3),
            "direct_dns" => (&["dns", "direct-nameserver"], 3),
            "direct_policy" => (&["dns", "direct-nameserver-follow-policy"], 1),
            "fake_filter" => (&["dns", "fake-ip-filter"], 3),
            "dns_policy" => (&["dns", "nameserver-policy"], 4),
            "geo_filter" => (&["dns", "fallback-filter", "geoip"], 1),
            "geo_code" => (&["dns", "fallback-filter", "geoip-code"], 0),
            "fallback_cidr" => (&["dns", "fallback-filter", "ipcidr"], 3),
            "fallback_domain" => (&["dns", "fallback-filter", "domain"], 3),
            "hosts" => (&["hosts"], 4),
            "cors_private" => (&["external-controller-cors", "allow-private-network"], 1),
            "cors_origins" => (&["external-controller-cors", "allow-origins"], 3),
            "geo_source" => {
                match value.as_str() {
                    // Mihomo's built-in GitHub defaults; kept as an explicit opt-out.
                    "MetaCubeX" => {
                        overrides.remove(Value::from("geox-url"));
                    }
                    "镜像" => {
                        set(overrides, &["geox-url"], crate::sources::mirror_geox());
                    }
                    _ => {
                        let urls = mapping(value)?;
                        for (_, v) in urls.as_mapping().unwrap() {
                            let u = v
                                .as_str()
                                .and_then(|s| url::Url::parse(s).ok())
                                .ok_or_else(|| anyhow!("GeoData 地址需要 HTTP(S) URL"))?;
                            if !matches!(u.scheme(), "http" | "https") {
                                bail!("GeoData 地址需要 HTTP(S) URL");
                            }
                        }
                        set(overrides, &["geox-url"], urls);
                    }
                }
                continue;
            }
            "geo_auto" => (&["geo-auto-update"], 1),
            "geo_interval" => (&["geo-update-interval"], 2),
            "tunnels" => (&["tunnels"], 5),
            "webui_path" => (&["external-ui"], 0),
            "webui" => {
                set(
                    overrides,
                    &["external-ui-url"],
                    crate::sources::ui_url(value).into(),
                );
                continue;
            }
            _ => continue,
        };
        if dns_disabled && path.first() == Some(&"dns") {
            continue;
        }
        let parsed = match kind {
            1 => {
                if !matches!(value.as_str(), "开启" | "关闭") {
                    bail!("开关值无效");
                }
                Value::Bool(value == "开启")
            }
            2 => {
                let n = value.parse::<u64>().map_err(|_| anyhow!("数值格式无效"))?;
                if key.ends_with("_port") && (n > 65535 || (key == "mixed_port" && n == 0)) {
                    bail!("端口应在 1–65535，其他端口可用 0 禁用");
                }
                if key == "mtu" && !(576..=65535).contains(&n) {
                    bail!("MTU 应在 576–65535");
                }
                n.into()
            }
            3 => list(value),
            4 => mapping(value)?,
            5 => {
                let parsed: Value =
                    serde_yaml_ng::from_str(value).map_err(|_| anyhow!("隧道 YAML 无效"))?;
                if !parsed.is_sequence() {
                    bail!("隧道配置需要 YAML 数组");
                }
                parsed
            }
            _ => {
                if key == "interface" && value == "自动" {
                    Value::String(String::new())
                } else {
                    value.clone().into()
                }
            }
        };
        set(overrides, path, parsed);
    }
    Ok(())
}

pub async fn preflight(
    fields: &BTreeMap<String, String>,
    candidate: &Value,
    previous: &serde_json::Value,
) -> Result<()> {
    let owned_device = previous["tun"]["enable"]
        .as_bool()
        .unwrap_or(false)
        .then(|| previous["tun"]["device"].as_str().unwrap_or("Meta"));
    check_tun_conflicts(candidate, owned_device)?;
    if fields.contains_key("bind_address") || fields.contains_key("allow_lan") {
        let address = candidate["bind-address"].as_str().unwrap_or("127.0.0.1");
        let address = if address == "*" { "0.0.0.0" } else { address };
        let ip = address
            .parse::<std::net::IpAddr>()
            .map_err(|_| anyhow!("绑定地址必须为本机 IP 或 *"))?;
        let _ = std::net::TcpListener::bind(std::net::SocketAddr::new(ip, 0))
            .map_err(|_| anyhow!("绑定地址不属于可用的本机接口"))?;
    }
    if fields.contains_key("dns_listen") && candidate["dns"]["enable"].as_bool().unwrap_or(false) {
        if let Some(listen) = candidate["dns"]["listen"]
            .as_str()
            .filter(|s| !s.is_empty())
        {
            if previous["dns"]["listen"].as_str() != Some(listen) {
                let address = listen
                    .parse::<std::net::SocketAddr>()
                    .map_err(|_| anyhow!("DNS 监听地址必须为 IP:端口"))?;
                let _ = std::net::UdpSocket::bind(address)
                    .map_err(|_| anyhow!("DNS 监听地址或端口不可用"))?;
            }
        }
    }
    for (field, key) in [
        ("mixed_port", "mixed-port"),
        ("socks_port", "socks-port"),
        ("http_port", "port"),
        ("redir_port", "redir-port"),
        ("tproxy_port", "tproxy-port"),
    ] {
        if !fields.contains_key(field) {
            continue;
        }
        let port = candidate[key].as_u64().unwrap_or(0);
        if port == 0 || previous[key].as_u64() == Some(port) {
            continue;
        }
        let _tcp = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port as u16))
            .map_err(|_| anyhow!("端口 {port} 已被占用"))?;
    }
    if fields.get("tun").is_some_and(|v| v == "开启")
        && !previous["tun"]["enable"].as_bool().unwrap_or(false)
    {
        let name = candidate["tun"]["device"].as_str().unwrap_or("Meta");
        if interface_exists(name).await? {
            bail!("TUN 网卡名称已被占用，请使用独立名称");
        }
    }
    Ok(())
}

/// Test whether a loopback TCP port can be bound right now.
pub fn port_is_free(port: u16) -> bool {
    port != 0 && std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).is_ok()
}

/// Return a free loopback port at or above `preferred`, skipping `reserved`.
pub fn available_port(preferred: u16, reserved: &[u16]) -> Option<u16> {
    let start = preferred.max(1);
    (start..=u16::MAX)
        .chain(1..start)
        .find(|port| !reserved.contains(port) && port_is_free(*port))
}

/// Reject competing TUN routing before changing configuration or starting a core.
pub fn check_tun_conflicts(candidate: &Value, owned_device: Option<&str>) -> Result<()> {
    check_tun_interfaces(
        candidate,
        owned_device,
        std::path::Path::new("/sys/class/net"),
    )
}

fn check_tun_interfaces(
    candidate: &Value,
    owned_device: Option<&str>,
    net: &std::path::Path,
) -> Result<()> {
    if !candidate["tun"]["enable"].as_bool().unwrap_or(false) {
        return Ok(());
    }
    let device = candidate["tun"]["device"].as_str().unwrap_or("Meta");
    let routes = candidate["tun"]["auto-route"].as_bool().unwrap_or(false)
        || candidate["tun"]["auto-redirect"].as_bool().unwrap_or(false);
    for entry in std::fs::read_dir(net)? {
        let entry = entry?;
        let name = entry.file_name();
        if name.to_str() == owned_device {
            continue;
        }
        if name == device {
            bail!("TUN 网卡名称已被占用，请使用独立名称");
        }
        let flag = |file: &str| {
            std::fs::read_to_string(entry.path().join(file))
                .ok()
                .and_then(|value| {
                    u32::from_str_radix(value.trim().trim_start_matches("0x"), 16).ok()
                })
                .unwrap_or(0)
        };
        if routes && flag("tun_flags") & 1 != 0 && flag("flags") & 1 != 0 {
            bail!(
                "检测到其他活动 TUN 网卡，为避免路由和 DNS 冲突，请先在对应应用中关闭 TUN 后重试"
            );
        }
    }
    Ok(())
}

async fn interface_exists(name: &str) -> Result<bool> {
    let status = tokio::process::Command::new("ip")
        .args(["link", "show", "dev", name])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .await
        .map_err(|_| anyhow!("TUN 验证需要 Linux iproute2"))?;
    Ok(status.success())
}
pub async fn verify_tun_state(name: &str, expected: bool) -> Result<()> {
    for _ in 0..50 {
        if interface_exists(name).await? == expected {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let state = tokio::process::Command::new("ip")
        .args(["-brief", "link", "show", "dev", name])
        .output()
        .await
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|output| !output.is_empty())
        .unwrap_or_else(|| "不存在".into());
    bail!(
        "TUN 网卡未在 5 秒内{}（当前：{state}）；请检查权限服务和 core.log",
        if expected { "创建" } else { "移除" }
    )
}

pub async fn verify_tun(fields: &BTreeMap<String, String>, candidate: &Value) -> Result<()> {
    let Some(value) = fields.get("tun") else {
        return Ok(());
    };
    let name = candidate["tun"]["device"].as_str().unwrap_or("Meta");
    verify_tun_state(name, value == "开启")
        .await
        .map_err(|error| anyhow!("{error}，原配置已恢复"))
}

/// Mihomo's TUN interface monitor takes the first default route from the
/// netlink dump, so a host with several default routes can bind the core to an
/// uplink without internet. Choose the lowest-metric route like the kernel, and
/// only when the choice is real; single-uplink hosts keep the built-in monitor
/// so interface changes stay automatic.
pub fn pick_egress(routes: &str, exclude: &str) -> Option<String> {
    let routes: Vec<serde_json::Value> = serde_json::from_str(routes).ok()?;
    let mut candidates: Vec<(u64, &str)> = Vec::new();
    for route in &routes {
        if route["dst"].as_str() != Some("default") {
            continue;
        }
        let link_down = route["flags"]
            .as_array()
            .is_some_and(|flags| flags.iter().any(|flag| flag.as_str() == Some("linkdown")));
        let Some(device) = route["dev"].as_str().filter(|device| !device.is_empty()) else {
            continue;
        };
        if link_down || device == exclude {
            continue;
        }
        candidates.push((route["metric"].as_u64().unwrap_or(0), device));
    }
    candidates.sort_unstable();
    let (_, first) = *candidates.first()?;
    candidates
        .iter()
        .any(|(_, device)| *device != first)
        .then(|| first.to_string())
}

/// Decide whether an enabled TUN needs an explicit egress interface. A saved
/// `interface-name` (设置 → 基础网络 → 出口接口) always wins; otherwise the
/// lowest-metric default route is pinned, which matches what the kernel picks.
pub fn pin_tun_egress(overrides: &Mapping, routes: &str) -> Option<String> {
    let tun_enabled = overrides
        .get(Value::from("tun"))
        .and_then(|tun| tun.get("enable"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !tun_enabled {
        return None;
    }
    let explicit = overrides
        .get(Value::from("interface-name"))
        .and_then(Value::as_str)
        .is_some_and(|interface| !interface.trim().is_empty());
    if explicit {
        return None;
    }
    let device = overrides
        .get(Value::from("tun"))
        .and_then(|tun| tun.get("device"))
        .and_then(Value::as_str)
        .unwrap_or("Meta");
    pick_egress(routes, device)
}

pub async fn default_routes() -> Option<String> {
    let output = tokio::process::Command::new("ip")
        .args(["-j", "route", "show", "default"])
        .stdin(std::process::Stdio::null())
        .output()
        .await
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod egress_tests {
    use super::*;

    const MULTI: &str = r#"[{"dst":"default","gateway":"192.168.31.1","dev":"wlan0","protocol":"dhcp","metric":600,"flags":[]},{"dst":"default","gateway":"192.168.123.1","dev":"eth0","protocol":"static","metric":20100,"flags":[]}]"#;

    #[test]
    fn lowest_metric_wins_when_multiple_default_routes_exist() {
        assert_eq!(pick_egress(MULTI, "cvtun0").as_deref(), Some("wlan0"));
        assert_eq!(pick_egress(MULTI, "wlan0"), None);
        let tie = r#"[{"dst":"default","dev":"eth1","metric":600},{"dst":"default","dev":"eth0","metric":600}]"#;
        assert_eq!(pick_egress(tie, "").as_deref(), Some("eth0"));
    }

    #[test]
    fn single_or_repeated_uplinks_keep_automatic_detection() {
        let single = r#"[{"dst":"default","dev":"wlan0","metric":600}]"#;
        assert_eq!(pick_egress(single, ""), None);
        let repeated = r#"[{"dst":"default","dev":"wlan0","metric":600},{"dst":"default","dev":"wlan0","metric":1000}]"#;
        assert_eq!(pick_egress(repeated, ""), None);
    }

    #[test]
    fn link_down_and_non_default_routes_are_ignored() {
        let routes = r#"[{"dst":"default","dev":"eth0","metric":100,"flags":["linkdown"]},{"dst":"10.0.0.0/8","dev":"eth1","metric":0},{"dst":"default","dev":"wlan0","metric":600}]"#;
        assert_eq!(pick_egress(routes, ""), None);
        let both = r#"[{"dst":"default","dev":"eth0","metric":100,"flags":["linkdown"]},{"dst":"default","dev":"wlan0","metric":600},{"dst":"default","dev":"usb0","metric":20100}]"#;
        assert_eq!(pick_egress(both, "").as_deref(), Some("wlan0"));
    }

    #[test]
    fn invalid_output_never_changes_the_default_behavior() {
        assert_eq!(pick_egress("not json", ""), None);
        assert_eq!(pick_egress("[]", ""), None);
        assert_eq!(pick_egress(r#"[{"dst":"default","metric":10}]"#, ""), None);
    }

    #[test]
    fn explicit_egress_and_disabled_tun_skip_the_override() {
        let mut overrides = Mapping::new();
        set(&mut overrides, &["tun", "enable"], true.into());
        set(&mut overrides, &["tun", "device"], "cvtun0".into());
        assert_eq!(pin_tun_egress(&overrides, MULTI).as_deref(), Some("wlan0"));
        set(&mut overrides, &["interface-name"], "eth1".into());
        assert_eq!(pin_tun_egress(&overrides, MULTI), None);
        set(&mut overrides, &["interface-name"], "".into());
        assert_eq!(pin_tun_egress(&overrides, MULTI).as_deref(), Some("wlan0"));
        let mut disabled = Mapping::new();
        set(&mut disabled, &["tun", "enable"], false.into());
        assert_eq!(pin_tun_egress(&disabled, MULTI), None);
        assert_eq!(pin_tun_egress(&Mapping::new(), MULTI), None);
    }
}

#[cfg(test)]
mod tun_conflict_tests {
    use super::*;

    #[test]
    fn occupied_port_falls_back_to_a_free_one() {
        let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let occupied = listener.local_addr().unwrap().port();
        assert!(!port_is_free(occupied));
        let free = available_port(occupied, &[]).unwrap();
        assert_ne!(free, occupied);
        assert!(port_is_free(free));
    }

    #[test]
    fn reserved_port_is_skipped_when_picking_a_fallback() {
        let first = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let occupied = first.local_addr().unwrap().port();
        let reserved = available_port(occupied, &[]).unwrap();
        let _second =
            std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, reserved)).unwrap();
        let next = available_port(occupied, &[reserved]).unwrap();
        assert_ne!(next, occupied);
        assert_ne!(next, reserved);
    }

    #[test]
    fn competing_tun_is_rejected_before_start_but_owned_and_disabled_are_allowed() {
        let net = tempfile::tempdir().unwrap();
        let other = net.path().join("Meta");
        std::fs::create_dir(&other).unwrap();
        std::fs::write(other.join("tun_flags"), "0x0001\n").unwrap();
        std::fs::write(other.join("flags"), "0x1003\n").unwrap();
        let mut config: Value =
            serde_yaml_ng::from_str("tun: {enable: true, device: cvtun0, auto-route: true}")
                .unwrap();
        assert!(check_tun_interfaces(&config, None, net.path()).is_err());
        assert!(check_tun_interfaces(&config, Some("Meta"), net.path()).is_ok());
        config["tun"]["enable"] = false.into();
        assert!(check_tun_interfaces(&config, None, net.path()).is_ok());
        config["tun"]["enable"] = true.into();
        config["tun"]["auto-route"] = false.into();
        assert!(check_tun_interfaces(&config, None, net.path()).is_ok());
        config["tun"]["device"] = "Meta".into();
        assert!(check_tun_interfaces(&config, None, net.path()).is_err());
        config["tun"]["device"] = "cvtun0".into();
        config["tun"]["auto-route"] = true.into();
        std::fs::write(other.join("flags"), "0x1002\n").unwrap();
        assert!(check_tun_interfaces(&config, None, net.path()).is_ok());
        std::fs::write(other.join("flags"), "0x1003\n").unwrap();
        std::fs::write(other.join("tun_flags"), "0x0002\n").unwrap();
        assert!(check_tun_interfaces(&config, None, net.path()).is_ok());
    }
}
