use crate::{
    app::{App, Confirm, Field, SaveTarget},
    core::{Command, CoreEvent, LogEvent, Snapshot},
    locale::{self, Language},
    model::*,
    settings::{self, Kind},
    subscriptions::{self, StoredProfile},
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

pub const SPINNER_FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
pub const SPINNER_INTERVAL: Duration = Duration::from_millis(80);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingKind {
    SelectNode,
    SwitchMode,
    SwitchProfile,
    RefreshProfile,
    ApplyProfile,
    DeleteProfile,
    ApplyEnhancement,
    DelayTest,
    UnfixGroup,
    ToggleRule,
    EditRule,
    ResetRules,
    CloseConnection,
    CloseAllConnections,
    UpdateProvider,
    UpdateGeo,
    UpdateUi,
    UpgradeCore,
    SystemProxy,
    TunConfig,
    TunService,
    ApplySettings,
    ReloadCore,
    RestartCore,
    Backup,
    UnlockDetect,
    OpenExternal,
    Refresh,
    Generic,
}

#[derive(Clone, Debug)]
pub struct PendingOp {
    pub kind: PendingKind,
    pub label: &'static str,
    pub target: Option<String>,
    pub group: Option<String>,
    pub profile_index: Option<usize>,
    pub rule_index: Option<usize>,
    pub started_at: Instant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingView {
    pub kind: PendingKind,
    pub spinner: &'static str,
    pub label: String,
    pub target: Option<String>,
    pub group: Option<String>,
    pub elapsed_text: String,
    pub summary: String,
}

impl PendingOp {
    pub fn new(kind: PendingKind, label: &'static str) -> Self {
        Self {
            kind,
            label,
            target: None,
            group: None,
            profile_index: None,
            rule_index: None,
            started_at: Instant::now(),
        }
    }
    pub fn with_target(mut self, target: impl Into<String>) -> Self {
        let target = target.into();
        if !target.is_empty() {
            self.target = Some(target);
        }
        self
    }
    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        let group = group.into();
        if !group.is_empty() {
            self.group = Some(group);
        }
        self
    }
    pub fn with_profile_index(mut self, index: usize) -> Self {
        self.profile_index = Some(index);
        self
    }
    pub fn with_rule_index(mut self, index: usize) -> Self {
        self.rule_index = Some(index);
        self
    }
    pub fn elapsed(&self) -> Duration {
        self.started_at.elapsed()
    }
    pub fn elapsed_text(&self) -> String {
        format!("{:.1}s", self.elapsed().as_secs_f64())
    }
    pub fn spinner(&self) -> &'static str {
        let step = (self.elapsed().as_millis() / SPINNER_INTERVAL.as_millis()) as usize;
        SPINNER_FRAMES[step % SPINNER_FRAMES.len()]
    }
    pub fn summary(&self, language: Language) -> String {
        let label = locale::translate(self.label, language);
        let detail = self
            .target
            .as_deref()
            .map(|target| {
                if self.kind == PendingKind::SwitchMode {
                    locale::translate(target, language)
                } else {
                    target.to_string()
                }
            })
            .or_else(|| self.group.clone());
        match detail {
            Some(detail) if !detail.is_empty() => {
                let sep = if language == Language::English {
                    ": "
                } else {
                    "："
                };
                format!("{label}{sep}{detail}")
            }
            _ => format!("{label}…"),
        }
    }
    pub fn completion_status(&self) -> Option<String> {
        let target = self.target.as_deref().filter(|s| !s.is_empty());
        let group = self.group.as_deref().filter(|s| !s.is_empty());
        match self.kind {
            PendingKind::Backup | PendingKind::UnlockDetect | PendingKind::OpenExternal => None,
            PendingKind::SelectNode => Some(match target {
                Some(node) => format!("已切换节点：{node}"),
                None => "已切换节点".into(),
            }),
            PendingKind::SwitchMode => Some(match target {
                Some(mode) => format!("代理模式已切换为 {mode}"),
                None => "代理模式已切换".into(),
            }),
            PendingKind::SwitchProfile => Some(match target {
                Some(name) => format!("已切换订阅：{name}"),
                None => "已切换订阅".into(),
            }),
            PendingKind::RefreshProfile => Some(match target {
                Some(name) => format!("订阅已更新：{name}"),
                None => "订阅已更新".into(),
            }),
            PendingKind::ApplyProfile => Some("订阅配置已保存并应用".into()),
            PendingKind::DeleteProfile => Some("订阅已删除".into()),
            PendingKind::ApplyEnhancement => Some("配置增强已应用".into()),
            PendingKind::DelayTest => Some(match group {
                Some(group) => format!("测速已完成：{group}"),
                None => "测速已完成".into(),
            }),
            PendingKind::UnfixGroup => Some(match group {
                Some(group) => format!("已恢复自动选择：{group}"),
                None => "已恢复自动选择".into(),
            }),
            PendingKind::ToggleRule => Some("规则状态已更新".into()),
            PendingKind::EditRule => Some("规则覆写已应用".into()),
            PendingKind::ResetRules => Some("规则覆写已重置".into()),
            PendingKind::CloseConnection => Some("已关闭选中连接".into()),
            PendingKind::CloseAllConnections => Some("已关闭全部连接".into()),
            PendingKind::UpdateProvider => Some(match target {
                Some(name) => format!("规则集合已更新：{name}"),
                None => "规则集合已更新".into(),
            }),
            PendingKind::UpdateGeo => Some("GeoData 已更新".into()),
            PendingKind::UpdateUi => Some("网页界面已更新".into()),
            PendingKind::UpgradeCore => Some("内核已更新".into()),
            PendingKind::SystemProxy => Some("系统代理设置已应用".into()),
            PendingKind::TunConfig => Some("TUN 配置已应用".into()),
            PendingKind::ApplySettings => Some("配置更改已应用".into()),
            PendingKind::ReloadCore => Some("mihomo 配置已重载".into()),
            PendingKind::Refresh => Some("状态已刷新".into()),
            PendingKind::TunService | PendingKind::RestartCore | PendingKind::Generic => {
                Some("mihomo 操作已完成".into())
            }
        }
    }
}

pub fn format_timestamp_utc(secs: u64) -> String {
    if secs == 0 {
        return "已下载".into();
    }
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    // Howard Hinnant's civil_from_days algorithm (UTC Gregorian calendar).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

fn mode_label(mode: &str) -> &'static str {
    match mode {
        "global" => "全局",
        "direct" => "直连",
        _ => "规则",
    }
}

#[derive(Clone, Debug, Default)]
pub struct ProxyGroupMeta {
    pub kind: String,
    pub selected: String,
    pub hidden: bool,
    pub all: Vec<String>,
}

pub struct ManagedSettings {
    pub controller: String,
    pub secret: String,
    pub port: u16,
    pub binary: PathBuf,
}
pub struct LiveState {
    pub endpoint: String,
    pub connected: bool,
    /// The core only listens after its first configuration parse; distinguish a
    /// slow start from a dropped connection that was previously healthy.
    pub ever_connected: bool,
    pub pending: bool,
    pub pending_op: Option<PendingOp>,
    pub version: String,
    pub error: String,
    pub log_status: String,
    pub system_proxy_status: String,
    pub service_status: String,
    pub config: Value,
    pub members: BTreeMap<String, Vec<String>>,
    pub group_meta: BTreeMap<String, ProxyGroupMeta>,
    pub connection_ids: Vec<String>,
    pub rule_indices: Vec<usize>,
    pub providers: Vec<Vec<String>>,
    pub downloaded: u64,
    pub uploaded: u64,
    pub memory: Option<u64>,
    pub down_rate: Option<u64>,
    pub up_rate: Option<u64>,
    pub history: VecDeque<u64>,
    pub sample_at: Option<Instant>,
    pub outbox: Vec<Command>,
    pub profiles: Vec<StoredProfile>,
    pub managed: Option<ManagedSettings>,
    pub workspace: crate::workspace::WorkspaceState,
    pub backups: Vec<crate::backup::BackupMeta>,
    pub backups_remote: bool,
    pub tun_capable: bool,
    reset_proxy_group: bool,
    preserve_status_on_complete: bool,
}
impl LiveState {
    pub fn new(
        endpoint: String,
        profiles: Vec<StoredProfile>,
        managed: Option<ManagedSettings>,
    ) -> Self {
        let tun_capable = managed
            .as_ref()
            .is_some_and(|settings| crate::service::tun_ready(&settings.binary));
        Self {
            endpoint,
            connected: false,
            ever_connected: false,
            pending: false,
            pending_op: None,
            version: String::new(),
            error: String::new(),
            log_status: "日志流连接中".into(),
            system_proxy_status: "检测中".into(),
            service_status: "检测中".into(),
            config: Value::Null,
            members: BTreeMap::new(),
            group_meta: BTreeMap::new(),
            connection_ids: vec![],
            rule_indices: vec![],
            providers: vec![],
            downloaded: 0,
            uploaded: 0,
            memory: None,
            down_rate: None,
            up_rate: None,
            history: VecDeque::new(),
            sample_at: None,
            outbox: vec![],
            profiles,
            managed,
            workspace: crate::workspace::WorkspaceState::default(),
            backups: Vec::new(),
            backups_remote: false,
            tun_capable,
            reset_proxy_group: false,
            preserve_status_on_complete: false,
        }
    }
    pub fn is_pending(&self) -> bool {
        self.pending || self.pending_op.is_some()
    }
    pub fn set_pending(&mut self, op: PendingOp) {
        self.pending = true;
        self.pending_op = Some(op);
    }
    pub fn clear_pending(&mut self) -> Option<PendingOp> {
        self.pending = false;
        self.pending_op.take()
    }
    pub fn resolve_chain(&self, start: &str) -> Vec<String> {
        let mut chain = vec![start.to_string()];
        let mut visited = BTreeSet::from([start.to_string()]);
        let mut current = start;
        for _ in 0..16 {
            let Some(next) = self
                .group_meta
                .get(current)
                .map(|meta| meta.selected.as_str())
                .filter(|next| !next.is_empty())
            else {
                break;
            };
            if !visited.insert(next.to_string()) {
                break;
            }
            chain.push(next.to_string());
            current = next;
        }
        chain
    }
    pub fn display_target(&self, name: &str) -> String {
        let chain = self.resolve_chain(name);
        if chain.len() > 1 {
            chain.join(" → ")
        } else {
            name.to_string()
        }
    }
}
pub fn bytes(value: u64) -> String {
    let n = value as f64;
    for (unit, scale) in [("GiB", 1073741824.0), ("MiB", 1048576.0), ("KiB", 1024.0)] {
        if n >= scale {
            return format!("{:.2} {unit}", n / scale);
        }
    }
    format!("{value} B")
}
fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
fn arr(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn flag(value: bool) -> String {
    if value { "开启" } else { "关闭" }.into()
}
pub const UI_KEYS: &[&str] = &[
    "language",
    "theme",
    "accent",
    "compact",
    "traffic_graph",
    "memory",
    "start_page",
    "mouse",
    "vim",
    "env_type",
    "refresh",
    "test_url",
    "timeout",
];

impl App {
    pub fn new_live(
        dir: PathBuf,
        endpoint: String,
        profiles: Vec<StoredProfile>,
        active: usize,
        managed: Option<ManagedSettings>,
    ) -> anyhow::Result<Self> {
        let mut state = DemoState::default();
        state.nodes.clear();
        state.groups.clear();
        state.profiles.clear();
        state.enhancements.clear();
        state.connections.clear();
        state.rules.clear();
        state.logs.clear();
        state.unlocks = crate::extras::initial();
        state.backups.clear();
        for profile in &profiles {
            state.profiles.push(Profile {
                name: profile.name.clone(),
                url: profile.url.clone(),
                interval: "—".into(),
                used: 0,
                total: 0,
                updated: "已下载".into(),
                content: String::new(),
            });
        }
        state.active_profile = active.min(profiles.len().saturating_sub(1));
        state.settings.insert("system_proxy".into(), "关闭".into());
        let file = dir.join("live-preferences.json");
        if file.exists() {
            let preferences: BTreeMap<String, String> = serde_json::from_slice(&fs::read(file)?)
                .map_err(|_| anyhow::anyhow!("界面偏好文件损坏"))?;
            for (key, value) in preferences {
                if UI_KEYS.contains(&key.as_str()) {
                    state.settings.insert(key, value);
                }
            }
        }
        let mut app = Self::new(state, dir);
        app.live = Some(LiveState::new(endpoint, profiles, managed));
        if app.live.as_ref().unwrap().managed.is_some() {
            let snapshot = crate::workspace::load(&app.data_dir)?;
            app.apply_workspace(snapshot);
            app.state.active_profile = active;
        }
        if let Some(managed) = app.live.as_ref().and_then(|l| l.managed.as_ref()) {
            app.state.settings.insert(
                "controller".into(),
                if managed.controller.is_empty() {
                    "关闭"
                } else {
                    "开启"
                }
                .into(),
            );
            app.state
                .settings
                .insert("controller_addr".into(), managed.controller.clone());
            app.state
                .settings
                .insert("secret".into(), managed.secret.clone());
            if !app
                .live
                .as_ref()
                .unwrap()
                .workspace
                .preferences
                .contains_key("webui_url")
            {
                if let Ok(address) = managed.controller.parse::<std::net::SocketAddr>() {
                    let host = if address.ip().is_unspecified() {
                        std::net::Ipv4Addr::LOCALHOST.into()
                    } else {
                        address.ip()
                    };
                    app.state.settings.insert(
                        "webui_url".into(),
                        format!(
                            "http://{}/ui/",
                            std::net::SocketAddr::new(host, address.port())
                        ),
                    );
                }
            }
        }
        if app.live.as_ref().is_some_and(|live| {
            !live.tun_capable
                && live.managed.is_some()
                && live
                    .workspace
                    .overrides
                    .get(serde_yaml_ng::Value::from("tun"))
                    .and_then(|tun| tun.get("enable"))
                    .and_then(serde_yaml_ng::Value::as_bool)
                    .unwrap_or(false)
        }) {
            app.tun_after_restart = Some(crate::workspace::WorkspaceCommand::Settings(
                BTreeMap::from([("tun".into(), "开启".into())]),
            ));
            app.tun_password_form();
        }
        app.status = "正在连接 mihomo…".into();
        Ok(app)
    }
    pub fn save_preferences(&self) -> anyhow::Result<()> {
        let values: BTreeMap<_, _> = self
            .state
            .settings
            .iter()
            .filter(|(k, _)| UI_KEYS.contains(&k.as_str()))
            .collect();
        subscriptions::private_write(
            &self.data_dir.join("live-preferences.json"),
            &serde_json::to_vec_pretty(&values)?,
        )
    }
    pub fn handle_core(&mut self, event: CoreEvent) -> bool {
        match event {
            CoreEvent::ApplicationUpdate(event) => {
                self.handle_application_update(event);
                true
            }
            CoreEvent::Extra(result) => {
                match result {
                    crate::extras::ExtraResult::Detected(items) => {
                        for (i, item) in items {
                            if let Some(row) = self.state.unlocks.get_mut(i) {
                                *row = item;
                            }
                        }
                        self.status = "检测完成；结果表示网页可达性，地区为出口参考".into();
                    }
                    crate::extras::ExtraResult::Opened => self.status = "已请求打开".into(),
                }
                if let Some(live) = self.live.as_mut() {
                    live.preserve_status_on_complete = true;
                }
                true
            }
            CoreEvent::Backups(result) => {
                if let Some(snapshot) = result.restored {
                    self.apply_workspace(snapshot);
                }
                let live = self.live.as_mut().unwrap();
                live.backups = result.items;
                live.backups_remote = result.remote;
                live.preserve_status_on_complete = true;
                self.status = result.message;
                true
            }
            CoreEvent::ServiceStatus(status) => {
                let live = self.live.as_mut().unwrap();
                if live.service_status == status {
                    return false;
                }
                live.service_status = status;
                true
            }
            CoreEvent::SystemProxyStatus(status) => {
                let live = self.live.as_mut().unwrap();
                if live.system_proxy_status == status {
                    return false;
                }
                if matches!(status.as_str(), "开启" | "关闭") {
                    self.state
                        .settings
                        .insert("system_proxy".into(), status.clone());
                }
                live.system_proxy_status = status;
                true
            }
            CoreEvent::BackgroundNotice(status) => {
                if !self.live.as_ref().unwrap().is_pending() {
                    self.status = status;
                    return true;
                }
                false
            }
            CoreEvent::ProfileImported { request, result } => {
                if self.profile_import_pending.take() != Some(request) {
                    return false;
                }
                self.profile_import_started = None;
                let requested_url = self.profile_import_url.take();
                match result {
                    Ok(imported) => {
                        let crate::subscriptions::FetchedProfile {
                            content,
                            proxies,
                            groups,
                            suggested_name,
                            ..
                        } = imported;
                        if let Some(crate::app::Modal::Form {
                            fields,
                            error,
                            target: SaveTarget::Profile(_),
                            ..
                        }) = &mut self.modal
                        {
                            let unchanged =
                                fields.iter().find(|field| field.key == "url").is_some_and(
                                    |field| Some(field.value.trim()) == requested_url.as_deref(),
                                );
                            if unchanged {
                                if let Some(field) =
                                    fields.iter_mut().find(|field| field.key == "content")
                                {
                                    field.value = content;
                                    field.cursor = field.value.len();
                                }
                                if let Some(field) = fields.iter_mut().find(|field| {
                                    field.key == "name" && field.value.trim().is_empty()
                                }) {
                                    field.value = suggested_name;
                                    field.cursor = field.value.len();
                                }
                                error.clear();
                                self.status = format!(
                                    "已导入 {proxies} 个节点、{groups} 个策略组；聚焦保存按钮后按 s 保存"
                                );
                            } else {
                                self.status = "订阅链接已更改，本次导入结果未写入表单".into();
                            }
                        } else {
                            self.status = "订阅已下载，但表单已关闭，未保存".into();
                        }
                    }
                    Err(message) => {
                        if let Some(crate::app::Modal::Form { error, .. }) = &mut self.modal {
                            *error = format!("导入失败：{message}");
                        }
                        self.status = "订阅配置导入失败".into();
                    }
                }
                true
            }
            CoreEvent::TunServiceInstalled(result) => {
                self.live.as_mut().unwrap().clear_pending();
                match result {
                    Ok(()) => {
                        self.live.as_mut().unwrap().tun_capable = true;
                        if self.tun_after_restart.is_some() {
                            self.restart_core = true;
                            self.status = "TUN 权限服务已安装，正在重启自管内核…".into();
                        } else {
                            self.status = "TUN 权限服务已安装".into();
                        }
                    }
                    Err(error) => {
                        self.tun_after_restart = None;
                        self.status = format!("TUN 权限服务安装失败：{error}");
                    }
                }
                true
            }
            CoreEvent::TunServiceUninstalled(result) => {
                self.live.as_mut().unwrap().clear_pending();
                match result {
                    Ok(()) => {
                        self.live.as_mut().unwrap().tun_capable = false;
                        self.tun_after_restart = None;
                        self.status = "TUN 权限服务已卸载".into();
                    }
                    Err(error) => self.status = format!("TUN 权限服务卸载失败：{error}"),
                }
                true
            }
            CoreEvent::Workspace(snapshot) => {
                self.apply_workspace(*snapshot);
                true
            }
            CoreEvent::WorkspaceRestart(snapshot) => {
                self.apply_workspace(*snapshot);
                self.restart_after_workspace = true;
                true
            }
            CoreEvent::Snapshot(snapshot) => {
                self.apply_snapshot(*snapshot);
                true
            }
            CoreEvent::Offline(error) => {
                let live = self.live.as_mut().unwrap();
                live.connected = false;
                live.error = error.clone();
                live.sample_at = None;
                live.down_rate = None;
                live.up_rate = None;
                self.status = if live.ever_connected {
                    format!("连接断开，自动重试：{error}")
                } else {
                    "内核初始化中，正在等待控制器就绪…".into()
                };
                true
            }
            CoreEvent::Completed(result) => {
                let live = self.live.as_mut().unwrap();
                let finished = live.clear_pending();
                let preserve_status = std::mem::take(&mut live.preserve_status_on_complete);
                match result {
                    Ok(()) => {
                        if self.restart_after_workspace {
                            self.restart_after_workspace = false;
                            self.restart_core = true;
                            self.status = "TUN 配置已保存，正在重启自管内核…".into();
                        } else {
                            self.tun_restart_rollback = None;
                            if !live.connected {
                                self.status = "操作已提交；状态刷新失败，正在重连".into();
                            } else if !preserve_status {
                                if let Some(message) =
                                    finished.as_ref().and_then(PendingOp::completion_status)
                                {
                                    self.status = message;
                                } else if finished.is_none() {
                                    self.status = "mihomo 操作已完成".into();
                                }
                            }
                        }
                    }
                    Err(error) => {
                        self.restart_after_workspace = false;
                        self.tun_restart_rollback = None;
                        self.status = format!("操作失败：{error}");
                    }
                }
                true
            }
        }
    }
    pub fn apply_workspace(&mut self, snapshot: crate::workspace::WorkspaceSnapshot) {
        if let Some(live) = &mut self.live {
            let previous = live
                .profiles
                .get(self.state.active_profile)
                .map(|p| (&p.name, &p.url));
            let next = snapshot
                .profiles
                .get(snapshot.active)
                .map(|p| (&p.name, &p.url));
            live.reset_proxy_group |= self.state.active_profile != snapshot.active
                || previous != next
                || snapshot
                    .state
                    .overrides
                    .get(serde_yaml_ng::Value::from("mode"))
                    .and_then(serde_yaml_ng::Value::as_str)
                    .is_some_and(|mode| mode == "rule" && self.state.mode != 0);
        }
        if let Some(mode) = snapshot
            .state
            .overrides
            .get(serde_yaml_ng::Value::from("mode"))
            .and_then(serde_yaml_ng::Value::as_str)
        {
            self.state.mode = match mode {
                "global" => 1,
                "direct" => 2,
                _ => 0,
            };
        }
        self.state.active_profile = snapshot.active;
        self.state.enhancements = snapshot.state.enhancements.clone();
        self.state
            .settings
            .extend(snapshot.state.preferences.clone());
        self.state.profiles = snapshot
            .profiles
            .iter()
            .map(|p| {
                let schedule = snapshot
                    .state
                    .schedules
                    .get(&p.file.to_string_lossy().into_owned());
                Profile {
                    name: p.name.clone(),
                    url: p.url.clone(),
                    interval: schedule
                        .map(|s| s.interval_minutes.to_string())
                        .unwrap_or("0".into()),
                    used: 0,
                    total: 0,
                    updated: schedule
                        .map(|s| format_timestamp_utc(s.updated_at))
                        .unwrap_or_else(|| "已下载".into()),
                    content: String::new(),
                }
            })
            .collect();
        let live = self.live.as_mut().unwrap();
        live.profiles = snapshot.profiles;
        live.workspace = snapshot.state;
        self.sync_language();
        self.selected = self.selected.min(self.rows().len().saturating_sub(1));
    }
    fn workspace_command(&mut self, command: crate::workspace::WorkspaceCommand) {
        if self.live.as_ref().unwrap().managed.is_none() {
            self.status = "此操作需要自管内核工作区".into();
            return;
        }
        let needs_tun_service = matches!(
            &command,
            crate::workspace::WorkspaceCommand::Settings(values)
                if values.get("tun").is_some_and(|value| value == "开启")
                    && self.live.as_ref().is_some_and(|live| !live.tun_capable)
        );
        if needs_tun_service {
            self.tun_after_restart = Some(command);
            self.confirm(
                "安装 TUN 权限服务",
                "TUN 需要 CAP_NET_ADMIN。确认后系统会提示输入管理员密码，安装仅维护当前工作区内核能力的 systemd 服务；完成后自动重启内核并继续开启 TUN。",
                Confirm::TunService,
            );
            return;
        }
        let tun_settings = match &command {
            crate::workspace::WorkspaceCommand::Settings(values) => values
                .keys()
                .any(|key| crate::network::TUN_SETTING_KEYS.contains(&key.as_str())),
            _ => false,
        };
        let rollback = tun_settings.then(|| {
            let live = self.live.as_ref().unwrap();
            crate::workspace::WorkspaceSnapshot {
                profiles: live.profiles.clone(),
                active: self.state.active_profile,
                state: live.workspace.clone(),
            }
        });
        if self.try_queue_core(Command::Workspace(command)) {
            self.restart_after_workspace = false;
            self.tun_restart_rollback = rollback;
        }
    }
    pub fn resume_tun_after_restart(&mut self) {
        self.restart_core = false;
        if let Some(command) = self.tun_after_restart.take() {
            self.workspace_command(command);
        }
    }
    pub fn handle_log(&mut self, event: LogEvent) -> bool {
        match event {
            LogEvent::Status(status) => {
                let live = self.live.as_mut().unwrap();
                if live.log_status == status {
                    return false;
                }
                live.log_status = status;
                self.page == Page::Logs || self.modal.is_some()
            }
            LogEvent::Entry { level, message } => {
                if self.paused {
                    return false;
                }
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                self.state.logs.push(Log {
                    time: format!(
                        "{:02}:{:02}:{:02}",
                        now / 3600 % 24,
                        now / 60 % 60,
                        now % 60
                    ),
                    level,
                    message,
                });
                if self.state.logs.len() > 300 {
                    self.state.logs.remove(0);
                }
                self.page == Page::Logs
            }
        }
    }
    fn apply_snapshot(&mut self, snapshot: Snapshot) {
        let previous_mode = self.state.mode;
        let reset_group = self.live.as_ref().unwrap().reset_proxy_group;
        let previous_group = (!reset_group)
            .then(|| self.state.groups.get(self.sub).map(|g| g.name.clone()))
            .flatten();
        let previous_node = if self.page == Page::Proxies {
            self.selected_id()
                .and_then(|i| self.state.nodes.get(i))
                .map(|n| n.name.clone())
        } else {
            None
        };
        let live = self.live.as_mut().unwrap();
        let was_connected = live.connected;
        let now = Instant::now();
        let down = snapshot.connections["downloadTotal"].as_u64().unwrap_or(0);
        let up = snapshot.connections["uploadTotal"].as_u64().unwrap_or(0);
        if let Some(last) = live.sample_at {
            let elapsed = now.duration_since(last).as_secs_f64().max(0.001);
            if down >= live.downloaded && up >= live.uploaded {
                live.down_rate = Some(((down - live.downloaded) as f64 / elapsed) as u64);
                live.up_rate = Some(((up - live.uploaded) as f64 / elapsed) as u64);
                live.history.push_back(live.down_rate.unwrap());
                if live.history.len() > 60 {
                    live.history.pop_front();
                }
            } else {
                live.down_rate = None;
                live.up_rate = None;
                live.history.clear();
            }
        }
        live.sample_at = Some(now);
        live.downloaded = down;
        live.uploaded = up;
        live.memory = snapshot.connections["memory"].as_u64();
        live.connected = true;
        live.ever_connected = true;
        live.error.clear();
        live.version = snapshot.version;
        self.state.mode = match snapshot.config["mode"].as_str() {
            Some("global") => 1,
            Some("direct") => 2,
            _ => 0,
        };
        for (field, key) in [
            ("allow_lan", "allow-lan"),
            ("ipv6", "ipv6"),
            ("unified_delay", "unified-delay"),
        ] {
            self.state.settings.insert(
                field.into(),
                flag(snapshot.config[key].as_bool().unwrap_or(false)),
            );
        }
        self.state.settings.insert(
            "tun".into(),
            flag(snapshot.config["tun"]["enable"].as_bool().unwrap_or(false)),
        );
        for (field, key) in [
            ("mixed_port", "mixed-port"),
            ("socks_port", "socks-port"),
            ("http_port", "port"),
            ("redir_port", "redir-port"),
            ("tproxy_port", "tproxy-port"),
        ] {
            self.state.settings.insert(
                field.into(),
                snapshot.config[key].as_u64().unwrap_or(0).to_string(),
            );
        }
        self.state.settings.insert(
            "log_level".into(),
            snapshot.config["log-level"]
                .as_str()
                .unwrap_or("info")
                .into(),
        );
        live.config = snapshot.config;
        self.state.nodes.clear();
        self.state.groups.clear();
        live.members.clear();
        live.group_meta.clear();
        if let Some(proxies) = snapshot.proxies["proxies"].as_object() {
            let mut raw_delays: BTreeMap<String, (bool, Option<u16>)> = BTreeMap::new();
            let mut all_groups: Vec<(Group, bool)> = Vec::new();
            for (name, proxy) in proxies {
                let history = arr(&proxy["history"]);
                let delay = history
                    .last()
                    .and_then(|v| v["delay"].as_u64())
                    .filter(|v| *v > 0)
                    .map(|v| v.min(65535) as u16);
                raw_delays.insert(name.clone(), (!history.is_empty(), delay));
                if proxy["all"].is_array() {
                    let all: Vec<String> = arr(&proxy["all"])
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect();
                    let kind = s(&proxy["type"]);
                    let selected = s(&proxy["now"]);
                    let hidden = proxy["hidden"].as_bool().unwrap_or(false);
                    live.members.insert(name.clone(), all.clone());
                    live.group_meta.insert(
                        name.clone(),
                        ProxyGroupMeta {
                            kind: kind.clone(),
                            selected: selected.clone(),
                            hidden,
                            all,
                        },
                    );
                    all_groups.push((
                        Group {
                            name: name.clone(),
                            kind,
                            selected,
                        },
                        hidden,
                    ));
                }
            }
            let visible: Vec<Group> = all_groups
                .iter()
                .filter(|(_, hidden)| !*hidden)
                .map(|(group, _)| group.clone())
                .collect();
            self.state.groups = if visible.is_empty() {
                all_groups.into_iter().map(|(group, _)| group).collect()
            } else {
                visible
            };
            for (name, proxy) in proxies {
                let own = raw_delays.get(name).copied().unwrap_or((false, None));
                let delay = if live.group_meta.contains_key(name) {
                    let chain = live.resolve_chain(name);
                    let leaf = chain.last().map(String::as_str).unwrap_or(name.as_str());
                    if leaf != name {
                        let leaf_delay = raw_delays.get(leaf).copied().unwrap_or((false, None));
                        if leaf_delay.0 {
                            leaf_delay.1
                        } else {
                            own.1
                        }
                    } else {
                        own.1
                    }
                } else {
                    own.1
                };
                self.state.nodes.push(Node {
                    name: name.clone(),
                    protocol: s(&proxy["type"]),
                    region: "—".into(),
                    delay,
                });
            }
        }
        self.state.rules.clear();
        live.rule_indices.clear();
        for (i, rule) in arr(&snapshot.rules["rules"]).iter().enumerate() {
            self.state.rules.push(Rule {
                kind: s(&rule["type"]),
                payload: s(&rule["payload"]),
                target: s(&rule["proxy"]),
                enabled: !rule["extra"]["disabled"].as_bool().unwrap_or(false),
            });
            live.rule_indices
                .push(rule["index"].as_u64().map(|n| n as usize).unwrap_or(i));
        }
        self.state.connections.clear();
        live.connection_ids.clear();
        for (i, c) in arr(&snapshot.connections["connections"]).iter().enumerate() {
            let m = &c["metadata"];
            let host = m["host"]
                .as_str()
                .filter(|s| !s.is_empty())
                .or(m["destinationIP"].as_str())
                .unwrap_or("—");
            self.state.connections.push(Connection {
                id: i as u32 + 1,
                host: format!("{host}:{}", m["destinationPort"].as_str().unwrap_or("")),
                process: m["process"]
                    .as_str()
                    .or(m["processPath"].as_str())
                    .unwrap_or("—")
                    .into(),
                network: s(&m["network"]),
                chain: arr(&c["chains"])
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" → "),
                rule: s(&c["rule"]),
                down: bytes(c["download"].as_u64().unwrap_or(0)),
                up: bytes(c["upload"].as_u64().unwrap_or(0)),
            });
            live.connection_ids.push(s(&c["id"]));
        }
        live.providers = snapshot.providers["providers"]
            .as_object()
            .map(|p| {
                p.iter()
                    .map(|(name, v)| {
                        vec![
                            name.clone(),
                            s(&v["behavior"]),
                            v["ruleCount"].as_u64().unwrap_or(0).to_string(),
                            s(&v["vehicleType"]),
                            s(&v["updatedAt"]),
                        ]
                    })
                    .collect()
            })
            .unwrap_or_default();
        if self.page == Page::Proxies {
            self.sub = previous_group
                .filter(|_| previous_mode == self.state.mode)
                .and_then(|name| self.state.groups.iter().position(|g| g.name == name))
                .unwrap_or_else(|| self.default_proxy_group());
        }
        self.live.as_mut().unwrap().reset_proxy_group = false;
        if let Some(name) = previous_node {
            self.selected = self
                .rows()
                .iter()
                .position(|row| self.state.nodes[row.id].name == name)
                .unwrap_or(0);
        }
        self.selected = self.selected.min(self.rows().len().saturating_sub(1));
        if !was_connected {
            self.status = "已连接 mihomo · 数据来自真实内核".into();
        }
    }
    pub fn queue_core(&mut self, command: Command) {
        self.try_queue_core(command);
    }

    fn pending_op_for(&self, command: &Command) -> Option<PendingOp> {
        use crate::backup::BackupCommand as B;
        use crate::extras::ExtraCommand as E;
        use crate::workspace::WorkspaceCommand as W;
        match command {
            Command::ImportProfile { .. }
            | Command::ApplicationUpdate(_)
            | Command::PollEvery(_) => None,
            Command::Select { group, node } => Some(
                PendingOp::new(PendingKind::SelectNode, "正在切换节点")
                    .with_group(group)
                    .with_target(node),
            ),
            Command::Mode(mode) => Some(
                PendingOp::new(PendingKind::SwitchMode, "正在切换代理模式")
                    .with_target(mode_label(mode)),
            ),
            Command::Delay { group, .. } => {
                Some(PendingOp::new(PendingKind::DelayTest, "正在测速").with_group(group))
            }
            Command::Unfix(group) => {
                Some(PendingOp::new(PendingKind::UnfixGroup, "正在恢复自动选择").with_group(group))
            }
            Command::DisableRule { index, .. } => Some(
                PendingOp::new(PendingKind::ToggleRule, "正在更新规则状态").with_rule_index(*index),
            ),
            Command::UpdateProvider(name) => Some(
                PendingOp::new(PendingKind::UpdateProvider, "正在更新规则集合").with_target(name),
            ),
            Command::Close(Some(id)) => {
                let mut op = PendingOp::new(PendingKind::CloseConnection, "正在关闭连接");
                if let Some(host) = self.live.as_ref().and_then(|live| {
                    live.connection_ids
                        .iter()
                        .position(|cid| cid == id)
                        .and_then(|idx| self.state.connections.get(idx))
                        .map(|c| c.host.clone())
                }) {
                    op = op.with_target(host);
                }
                Some(op)
            }
            Command::Close(None) => Some(PendingOp::new(
                PendingKind::CloseAllConnections,
                "正在关闭全部连接",
            )),
            Command::Upgrade { kind, .. } => Some(match kind.as_str() {
                "geo" => PendingOp::new(PendingKind::UpdateGeo, "正在更新 GeoData"),
                "ui" => PendingOp::new(PendingKind::UpdateUi, "正在更新网页界面"),
                _ => PendingOp::new(PendingKind::UpgradeCore, "正在更新内核"),
            }),
            Command::Patch(_) => Some(PendingOp::new(
                PendingKind::ApplySettings,
                "正在更新内核参数",
            )),
            Command::Reload(_) => Some(PendingOp::new(
                PendingKind::ReloadCore,
                "正在重载 mihomo 配置",
            )),
            Command::Refresh => Some(PendingOp::new(PendingKind::Refresh, "正在刷新内核状态")),
            Command::InstallTunService { .. } => Some(PendingOp::new(
                PendingKind::TunService,
                "正在安装 TUN 权限服务",
            )),
            Command::UninstallTunService { .. } => Some(PendingOp::new(
                PendingKind::TunService,
                "正在卸载 TUN 权限服务",
            )),
            Command::Backup(cmd) => Some(match cmd {
                B::List { .. } => PendingOp::new(PendingKind::Backup, "正在读取备份列表"),
                B::Create => PendingOp::new(PendingKind::Backup, "正在创建备份"),
                B::Restore { file, .. } => {
                    PendingOp::new(PendingKind::Backup, "正在恢复备份").with_target(file)
                }
                B::Delete { file, .. } => {
                    PendingOp::new(PendingKind::Backup, "正在删除备份").with_target(file)
                }
                B::Upload(file) => {
                    PendingOp::new(PendingKind::Backup, "正在上传备份").with_target(file)
                }
            }),
            Command::Extra(cmd) => Some(match cmd {
                E::Detect { indices, .. } => {
                    let mut op = PendingOp::new(PendingKind::UnlockDetect, "正在检测网页可达性");
                    if indices.len() == 1 {
                        if let Some(item) = self.state.unlocks.get(indices[0]) {
                            op = op.with_target(&item.name);
                        }
                    }
                    op
                }
                E::Open(_) => PendingOp::new(PendingKind::OpenExternal, "正在打开外部目标"),
            }),
            Command::Workspace(ws) => Some(match ws {
                W::Select(index) => {
                    let mut op = PendingOp::new(PendingKind::SwitchProfile, "正在切换订阅")
                        .with_profile_index(*index);
                    if let Some(p) = self.state.profiles.get(*index) {
                        op = op.with_target(&p.name);
                    }
                    op
                }
                W::Refresh(index) => {
                    let mut op = PendingOp::new(PendingKind::RefreshProfile, "正在更新订阅")
                        .with_profile_index(*index);
                    if let Some(p) = self.state.profiles.get(*index) {
                        op = op.with_target(&p.name);
                    }
                    op
                }
                W::PutProfile { index, name, .. } => {
                    let mut op = PendingOp::new(PendingKind::ApplyProfile, "正在保存并应用订阅")
                        .with_target(name);
                    if let Some(idx) = index {
                        op = op.with_profile_index(*idx);
                    }
                    op
                }
                W::Delete(index) => {
                    let mut op = PendingOp::new(PendingKind::DeleteProfile, "正在删除订阅")
                        .with_profile_index(*index);
                    if let Some(p) = self.state.profiles.get(*index) {
                        op = op.with_target(&p.name);
                    }
                    op
                }
                W::Move { .. } => PendingOp::new(PendingKind::ApplyProfile, "正在调整订阅顺序"),
                W::PutEnhancement { item, .. } => {
                    PendingOp::new(PendingKind::ApplyEnhancement, "正在应用配置增强")
                        .with_target(&item.name)
                }
                W::ToggleEnhancement(index) | W::DeleteEnhancement(index) => {
                    let mut op = PendingOp::new(PendingKind::ApplyEnhancement, "正在应用配置增强");
                    if let Some(e) = self.state.enhancements.get(*index) {
                        op = op.with_target(&e.name);
                    }
                    op
                }
                W::MoveEnhancement { .. } => {
                    PendingOp::new(PendingKind::ApplyEnhancement, "正在应用配置增强")
                }
                W::EditRule { .. } => PendingOp::new(PendingKind::EditRule, "正在应用规则覆写"),
                W::ResetRules => PendingOp::new(PendingKind::ResetRules, "正在重置规则覆写"),
                W::Read => PendingOp::new(PendingKind::Refresh, "正在重新载入工作区"),
                W::Restore { .. } => PendingOp::new(PendingKind::Backup, "正在恢复备份"),
                W::Settings(values) => {
                    if values.len() == 1 {
                        if let Some(mode) = values.get("mode") {
                            PendingOp::new(PendingKind::SwitchMode, "正在切换代理模式")
                                .with_target(mode_label(mode))
                        } else if let Some(port) = values.get("mixed_port") {
                            PendingOp::new(PendingKind::ApplySettings, "正在应用配置更改")
                                .with_target(format!("mixed-port {port}"))
                        } else if values.contains_key("system_proxy") {
                            PendingOp::new(PendingKind::SystemProxy, "正在切换系统代理")
                        } else if values
                            .keys()
                            .any(|k| crate::network::TUN_SETTING_KEYS.contains(&k.as_str()))
                        {
                            PendingOp::new(PendingKind::TunConfig, "正在应用 TUN 配置")
                        } else {
                            PendingOp::new(PendingKind::ApplySettings, "正在应用配置更改")
                        }
                    } else if values
                        .keys()
                        .any(|k| crate::network::TUN_SETTING_KEYS.contains(&k.as_str()))
                    {
                        PendingOp::new(PendingKind::TunConfig, "正在应用 TUN 配置")
                    } else if values.contains_key("system_proxy") {
                        PendingOp::new(PendingKind::SystemProxy, "正在切换系统代理")
                    } else {
                        PendingOp::new(PendingKind::ApplySettings, "正在应用配置更改")
                    }
                }
            }),
        }
    }

    fn try_queue_core(&mut self, command: Command) -> bool {
        let local_settings = matches!(&command,Command::Workspace(crate::workspace::WorkspaceCommand::Settings(values)) if values.keys().all(|k|["service","auto_launch","start_script","silent"].contains(&k.as_str())));
        let importing = matches!(&command, Command::ImportProfile { .. });
        let connected = self.live.as_ref().unwrap().connected;
        if !connected
            && !local_settings
            && !matches!(
                &command,
                Command::Backup(_)
                    | Command::Extra(_)
                    | Command::ImportProfile { .. }
                    | Command::InstallTunService { .. }
                    | Command::UninstallTunService { .. }
                    | Command::Workspace(crate::workspace::WorkspaceCommand::Read)
            )
        {
            self.status = "内核尚未连接，等待重连后再操作".into();
            return false;
        }
        if self.live.as_ref().unwrap().is_pending() && !importing {
            self.status = "上一个内核操作尚未完成".into();
            return false;
        }
        let pending_op = (!importing).then(|| {
            self.pending_op_for(&command)
                .unwrap_or_else(|| PendingOp::new(PendingKind::Generic, "正在执行 mihomo 操作"))
        });
        let live = self.live.as_mut().unwrap();
        if let Some(op) = pending_op {
            self.status = op.summary(Language::SimplifiedChinese);
            live.preserve_status_on_complete = false;
            live.set_pending(op);
        } else {
            self.status = "正在下载并校验订阅配置…".into();
        }
        live.outbox.push(command);
        true
    }

    pub fn import_profile_url(&mut self) {
        if self.profile_import_pending.is_some() {
            if let Some(crate::app::Modal::Form { error, .. }) = &mut self.modal {
                *error = "订阅正在导入，请等待当前下载完成".into();
            }
            return;
        }
        let Some(crate::app::Modal::Form { fields, target, .. }) = &self.modal else {
            return;
        };
        if !matches!(target, SaveTarget::Profile(_)) {
            return;
        }
        let get = |key: &str| {
            fields
                .iter()
                .find(|field| field.key == key)
                .map(|field| field.value.trim().to_owned())
                .unwrap_or_default()
        };
        let url = get("url");
        if !url::Url::parse(&url).is_ok_and(|parsed| {
            matches!(parsed.scheme(), "http" | "https") && parsed.host_str().is_some()
        }) {
            if let Some(crate::app::Modal::Form { error, .. }) = &mut self.modal {
                *error = "请先填写完整的 HTTP(S) 订阅文件链接".into();
            }
            return;
        }
        let proxy = get("proxy");
        if let Some(crate::app::Modal::Form { fields, .. }) = &mut self.modal {
            for field in fields {
                if field.key == "url" {
                    field.value = url.clone();
                    field.cursor = field.value.len();
                } else if field.key == "proxy" {
                    field.value = proxy.clone();
                    field.cursor = field.value.len();
                }
            }
        }
        self.profile_import_nonce = self.profile_import_nonce.wrapping_add(1);
        let request = self.profile_import_nonce;
        if self.try_queue_core(Command::ImportProfile {
            request,
            url: url.clone(),
            proxy: (!proxy.is_empty()).then_some(proxy),
        }) {
            self.profile_import_pending = Some(request);
            self.profile_import_started = Some(Instant::now());
            self.profile_import_url = Some(url);
            if let Some(crate::app::Modal::Form { error, .. }) = &mut self.modal {
                *error = "正在下载并校验订阅配置…".into();
            }
        }
    }
    pub fn activate_live(&mut self) {
        let Some(id) = self.selected_id() else { return };
        match self.page {
            Page::Home => match id {
                0 => self.workspace_command(crate::workspace::WorkspaceCommand::Settings(
                    BTreeMap::from([(
                        "system_proxy".into(),
                        if self.live.as_ref().unwrap().system_proxy_status == "开启" {
                            "关闭"
                        } else {
                            "开启"
                        }
                        .into(),
                    )]),
                )),
                1 => self.workspace_command(crate::workspace::WorkspaceCommand::Settings(
                    BTreeMap::from([
                        (
                            "tun".into(),
                            if self.state.value("tun") == "开启" {
                                "关闭"
                            } else {
                                "开启"
                            }
                            .into(),
                        ),
                        ("tun_device".into(), self.state.value("tun_device").into()),
                    ]),
                )),
                2 => {
                    self.command_live('m');
                }
                3 => self.mixed_port_form(),
                4 => self.navigate(Page::Profiles),
                5 => self.runtime_live(),
                7 => self.language_form(),
                _ => {
                    if let Some(proxy) = self.proxy_url() {
                        let command = match self.state.value("env_type") {
                            "fish" => format!(
                                "set -gx http_proxy '{proxy}'\nset -gx https_proxy '{proxy}'"
                            ),
                            "powershell" => {
                                format!("$env:http_proxy = '{proxy}'\n$env:https_proxy = '{proxy}'")
                            }
                            _ => {
                                format!("export http_proxy='{proxy}'\nexport https_proxy='{proxy}'")
                            }
                        };
                        self.detail("环境变量", command);
                    } else {
                        self.status = "没有可用代理端口".into();
                    }
                }
            },
            Page::Proxies => {
                let Some(group) = self.state.groups.get(self.sub) else {
                    return;
                };
                if matches!(group.kind.as_str(), "LoadBalance" | "Relay") {
                    self.status = "此策略组不支持手动固定选择".into();
                    return;
                }
                self.queue_core(Command::Select {
                    group: group.name.clone(),
                    node: self.state.nodes[id].name.clone(),
                });
            }
            Page::Profiles => {
                if self.sub == 0 {
                    self.workspace_command(crate::workspace::WorkspaceCommand::Select(id));
                } else {
                    self.workspace_command(crate::workspace::WorkspaceCommand::ToggleEnhancement(
                        id,
                    ));
                }
            }
            Page::Connections => {
                let c = &self.state.connections[id];
                self.detail("连接详情",format!("目标地址：{}\n进程：{}\n网络：{}\n出站链：{}\n规则：{}\n下载：{}\n上传：{}\n\n数据来源：mihomo",c.host,c.process,c.network,c.chain,c.rule,c.down,c.up));
            }
            Page::Rules if self.sub == 0 => {
                let index = self.live.as_ref().unwrap().rule_indices[id];
                self.queue_core(Command::DisableRule {
                    index,
                    disabled: self.state.rules[id].enabled,
                });
            }
            Page::Rules => self.detail(
                "规则集合",
                self.live.as_ref().unwrap().providers[id].join("\n"),
            ),
            Page::Logs => {
                let l = &self.state.logs[id];
                self.detail(format!("{} · {} UTC", l.level, l.time), l.message.clone());
            }
            Page::Unlock => self.detect_live(vec![id]),
            Page::Settings => {
                let section = settings::sections().remove(id);
                match section.name {
                    "安装 / 修复 TUN 权限服务" | "卸载 TUN 权限服务" => {
                        if self.live.as_ref().unwrap().managed.is_none() {
                            self.status = "此操作需要自管内核工作区".into();
                        } else if section.name == "卸载 TUN 权限服务" {
                            if self.state.value("tun") == "开启" {
                                self.status = "请先关闭当前工作区的 TUN，再卸载权限服务".into();
                            } else {
                                self.confirm(section.name, "仅卸载当前工作区的 TUN 权限和 DNS 服务，保留订阅与配置。", Confirm::UninstallTunService);
                            }
                        } else {
                            self.tun_after_restart = None;
                            self.confirm(section.name, "仅安装或修复当前工作区的权限和 DNS 服务，不开启 TUN。", Confirm::TunService);
                        }
                    }
                    "外观与布局" | "热键与终端" => {
                        let fields = section
                            .fields
                            .iter()
                            .filter(|f| UI_KEYS.contains(&f.key))
                            .map(|f| Field::from_spec(f, self.state.value(f.key)))
                            .collect();
                        self.form(section.name, fields, SaveTarget::Settings(id));
                    }
                    "启动与服务" | "系统代理" | "DNS 覆写" | "端口设置" | "虚拟网卡 TUN"
                    | "流量隧道"
                        if self.live.as_ref().unwrap().managed.is_some() =>
                    {
                        let fields = section
                            .fields
                            .iter()
                            .filter(|f|f.key!="silent")
                            .map(|f| Field::from_spec(f, self.state.value(f.key)))
                            .collect();
                        self.form(section.name, fields, SaveTarget::Settings(id));
                    }
                    "基础网络" if self.live.as_ref().unwrap().managed.is_some() => {
                        let fields = section
                            .fields
                            .iter()
                            .map(|f| Field::from_spec(f, self.state.value(f.key)))
                            .collect();
                        self.form(section.name, fields, SaveTarget::Settings(id));
                    }
                    "备份与恢复" if self.live.as_ref().unwrap().managed.is_some() => {
                        self.modal = Some(crate::app::Modal::Backups { selected: 0 });
                        self.queue_core(Command::Backup(crate::backup::BackupCommand::List {
                            remote: false,
                        }));
                    }
                    "外部控制器" if self.live.as_ref().unwrap().managed.is_some() => {
                        let fields = section
                            .fields
                            .iter()
                            .map(|f| Field::from_spec(f, self.state.value(f.key)))
                            .collect();
                        self.form("外部控制器 · 重启后生效", fields, SaveTarget::Settings(id));
                    }
                    "轻量模式" | "杂项设置" | "内核与 GeoData" | "网页界面"
                        if self.live.as_ref().unwrap().managed.is_some() =>
                    {
                        let fields = section
                            .fields
                            .iter()
                            .map(|f| Field::from_spec(f, self.state.value(f.key)))
                            .collect();
                        self.form(section.name, fields, SaveTarget::Settings(id));
                    }
                    "基础网络" => {
                        let fields = section
                            .fields
                            .iter()
                            .filter(|f| ["ipv6", "unified_delay", "log_level"].contains(&f.key))
                            .map(|f| Field::from_spec(f, self.state.value(f.key)))
                            .collect();
                        self.form("内核网络参数", fields, SaveTarget::Settings(id));
                    }
                    "运行配置" => self.runtime_live(),
                    "检查更新" => self.update_application(),
                    "关于 Clash Verge TUI" | "诊断与目录" => {
                        let live = self.live.as_ref().unwrap();
                        self.detail(section.name,format!("Clash Verge TUI v{}\nmihomo {}\n控制器：{}\n日志：{}\n状态目录：{}\n\n自管内核工作区：支持订阅、增强链、节点/模式切换、延迟测速、规则/连接管理、TUN、系统代理与加密备份。\nMIT",env!("CARGO_PKG_VERSION"),live.version,live.endpoint,live.log_status,self.data_dir.display()));
                    }
                    "桌面功能映射"=>self.detail("终端适配","托盘快捷操作对应首页控制；后台自启不打开窗口。\n字体、窗口装饰、桌面热键由终端和桌面环境管理。\n本客户端面向 Linux，支持简体中文、繁體中文与 English。"),
                    _=>self.detail(section.name,"此设置需要应用自管工作区，重启后再试。"),
                }
            }
        }
    }
    pub fn command_live(&mut self, c: char) -> bool {
        match c {
            't' | 's' | 'p' => return false,
            'm' if matches!(self.page, Page::Home | Page::Proxies) => {
                let mode = ["rule", "global", "direct"][(self.state.mode + 1) % 3].to_string();
                if self.live.as_ref().unwrap().managed.is_some() {
                    self.workspace_command(crate::workspace::WorkspaceCommand::Settings(
                        BTreeMap::from([("mode".into(), mode)]),
                    ));
                } else {
                    self.queue_core(Command::Mode(mode));
                }
            }
            'r' => match self.page {
                Page::Proxies => {
                    if let Some(g) = self.state.groups.get(self.sub) {
                        self.queue_core(Command::Delay {
                            group: g.name.clone(),
                            url: self.state.value("test_url").into(),
                            timeout: self
                                .state
                                .value("timeout")
                                .parse::<u32>()
                                .unwrap_or(5000)
                                .clamp(100, 30000),
                        });
                    }
                }
                Page::Rules if self.sub == 1 => {
                    if let Some(i) = self.selected_id() {
                        self.queue_core(Command::UpdateProvider(
                            self.live.as_ref().unwrap().providers[i][0].clone(),
                        ));
                    }
                }
                Page::Profiles => {
                    if self.sub == 0 {
                        if let Some(i) = self.selected_id() {
                            self.workspace_command(crate::workspace::WorkspaceCommand::Refresh(i));
                        }
                    } else {
                        self.workspace_command(crate::workspace::WorkspaceCommand::Read);
                    }
                }
                Page::Unlock => self.detect_live(self.rows().iter().map(|r| r.id).collect()),
                _ => self.queue_core(Command::Refresh),
            },
            'd' if self.page == Page::Connections => {
                if let Some(i) = self.selected_id() {
                    let id = self.live.as_ref().unwrap().connection_ids[i].clone();
                    self.confirm(
                        "关闭连接",
                        "关闭选中的真实网络连接？",
                        Confirm::CoreConnection(id),
                    );
                }
            }
            'D' if self.page == Page::Connections => self.confirm(
                "关闭全部连接",
                "关闭内核当前的全部网络连接？",
                Confirm::AllConnections,
            ),
            'c' if self.page == Page::Logs => {
                self.state.logs.clear();
                self.status = "已清空界面日志缓存".into();
            }
            'c' if self.page == Page::Proxies => {
                if let Some(g) = self.state.groups.get(self.sub) {
                    if matches!(g.kind.as_str(), "URLTest" | "Fallback") {
                        self.queue_core(Command::Unfix(g.name.clone()));
                    } else if let Some(target) = self
                        .selected_id()
                        .and_then(|id| self.state.nodes.get(id))
                        .map(|node| node.name.as_str())
                        .filter(|name| {
                            self.live
                                .as_ref()
                                .and_then(|live| live.group_meta.get(*name))
                                .is_some_and(|meta| {
                                    matches!(meta.kind.as_str(), "URLTest" | "Fallback")
                                })
                        })
                        .map(str::to_owned)
                    {
                        self.queue_core(Command::Unfix(target));
                    } else {
                        self.status = "此组没有自动选择固定状态".into();
                    }
                }
            }
            'u' if self.page == Page::Settings => {
                let name = self
                    .selected_id()
                    .map(|i| settings::sections()[i].name)
                    .unwrap_or("");
                match name {
                    "内核与 GeoData" => {
                        self.status = format!(
                            "mihomo v{} 随 Clash Verge TUI 一起更新",
                            crate::core_manager::MIHOMO_VERSION
                        )
                    }
                    "网页界面" => self.queue_core(Command::Upgrade {
                        kind: "ui".into(),
                        channel: None,
                    }),
                    _ => self.check_application_updates(),
                }
            }
            'g' if self.page == Page::Settings => self.queue_core(Command::Upgrade {
                kind: "geo".into(),
                channel: None,
            }),
            'o' if self.page == Page::Settings => {
                let name = self
                    .selected_id()
                    .map(|i| settings::sections()[i].name)
                    .unwrap_or("");
                let target = if name == "网页界面" {
                    self.state.value("webui_url").into()
                } else {
                    self.data_dir.to_string_lossy().into_owned()
                };
                self.queue_core(Command::Extra(crate::extras::ExtraCommand::Open(target)));
            }
            'x' if matches!(self.page, Page::Settings | Page::Logs) => self.export_live(),
            'e' if self.page == Page::Settings => self.activate_live(),
            'b' if self.page == Page::Settings => {
                self.queue_core(Command::Backup(crate::backup::BackupCommand::Create))
            }
            'R' if self.page == Page::Settings => {
                self.modal = Some(crate::app::Modal::Backups { selected: 0 });
                self.queue_core(Command::Backup(crate::backup::BackupCommand::List {
                    remote: false,
                }));
            }
            'a' | 'e' if self.page == Page::Rules && self.sub == 0 => {
                let index = if c == 'e' { self.selected_id() } else { None };
                let r = index.and_then(|i| self.state.rules.get(i));
                self.form(
                    "覆写当前规则列表",
                    vec![
                        Field::new(
                            "kind",
                            "规则类型",
                            r.map(|r| r.kind.as_str()).unwrap_or("DOMAIN-SUFFIX"),
                            Kind::Text,
                        ),
                        Field::new(
                            "payload",
                            "匹配内容",
                            r.map(|r| r.payload.as_str()).unwrap_or(""),
                            Kind::Text,
                        ),
                        Field::new(
                            "target",
                            "出站策略",
                            r.map(|r| r.target.as_str()).unwrap_or("DIRECT"),
                            Kind::Text,
                        ),
                    ],
                    SaveTarget::Rule(index),
                );
            }
            'd' if self.page == Page::Rules && self.sub == 0 => {
                if let Some(i) = self.selected_id() {
                    self.confirm(
                        "删除规则",
                        "删除后持久化覆写当前规则列表？",
                        Confirm::Rule(i),
                    );
                }
            }
            'R' if self.page == Page::Rules && self.sub == 0 => {
                self.workspace_command(crate::workspace::WorkspaceCommand::ResetRules)
            }
            'a' if self.page == Page::Profiles => self.edit_workspace_profile(None),
            'e' if self.page == Page::Profiles => {
                if let Some(i) = self.selected_id() {
                    self.edit_workspace_profile(Some(i));
                }
            }
            'i' if self.page == Page::Profiles && self.sub == 0 => {
                if let Some(i) = self.selected_id() {
                    let p = &self.live.as_ref().unwrap().profiles[i];
                    let origin = url::Url::parse(&p.url)
                        .ok()
                        .map(|u| u.origin().ascii_serialization())
                        .unwrap_or("本地文件".into());
                    let expiry = p
                        .usage()
                        .and_then(|(_, _, e)| e)
                        .map(|e| {
                            format!(
                                "{} 天",
                                e.saturating_sub(crate::workspace::timestamp())
                                    .div_ceil(86400)
                            )
                        })
                        .unwrap_or("未提供".into());
                    self.detail(
                        "订阅详情",
                        format!(
                            "名称：{}\n来源：{}\n节点：{}\n策略组：{}\n用量：{}\n到期剩余：{}",
                            p.name,
                            origin,
                            p.proxies,
                            p.groups,
                            p.usage_label(),
                            expiry
                        ),
                    );
                }
            }
            'v' if self.page == Page::Profiles && self.sub == 0 => {
                if let Some(i) = self.selected_id() {
                    match fs::read_to_string(&self.live.as_ref().unwrap().profiles[i].file) {
                        Ok(text) => self.form(
                            "编辑订阅 YAML",
                            vec![Field::new("content", "配置内容", &text, Kind::Multiline)],
                            SaveTarget::ProfileContent(i),
                        ),
                        Err(_) => self.status = "配置文件读取失败".into(),
                    }
                }
            }
            'd' if self.page == Page::Profiles => {
                if let Some(i) = self.selected_id() {
                    self.confirm(
                        "删除条目",
                        "删除该条目并重新校验当前配置？",
                        if self.sub == 0 {
                            Confirm::Profile(i)
                        } else {
                            Confirm::Enhancement(i)
                        },
                    );
                }
            }
            '[' | ']' if self.page == Page::Profiles => {
                if let Some(i) = self.selected_id() {
                    let len = if self.sub == 0 {
                        self.state.profiles.len()
                    } else {
                        self.state.enhancements.len()
                    };
                    let destination = if c == '[' {
                        i.saturating_sub(1)
                    } else {
                        (i + 1).min(len - 1)
                    };
                    self.workspace_command(if self.sub == 0 {
                        crate::workspace::WorkspaceCommand::Move {
                            index: i,
                            destination,
                        }
                    } else {
                        crate::workspace::WorkspaceCommand::MoveEnhancement {
                            index: i,
                            destination,
                        }
                    });
                }
            }
            'R' if self.page == Page::Profiles => {
                self.workspace_command(crate::workspace::WorkspaceCommand::Read)
            }
            'a' | 'e' | 'd' | 'v' | 'b' | 'R' | '[' | ']' => {
                self.detail("当前页面没有此操作", "可用操作见页面工具栏和帮助。")
            }
            _ => return false,
        }
        true
    }
    fn edit_workspace_profile(&mut self, index: Option<usize>) {
        let live = self.live.as_ref().unwrap();
        if live.managed.is_none() {
            self.status = "此操作需要自管内核工作区".into();
            return;
        }
        if self.sub == 0 {
            let p = index.and_then(|i| live.profiles.get(i));
            let interval = p
                .and_then(|p| {
                    live.workspace
                        .schedules
                        .get(&p.file.to_string_lossy().into_owned())
                })
                .map(|s| s.interval_minutes)
                .unwrap_or(720)
                .to_string();
            self.form(
                if index.is_some() {
                    "编辑订阅 / 链接导入"
                } else {
                    "添加订阅 / 链接导入"
                },
                vec![
                    Field::new(
                        "url",
                        "订阅文件链接",
                        p.map(|p| p.url.as_str()).unwrap_or(""),
                        Kind::Text,
                    ),
                    Field::new(
                        "content",
                        "订阅配置 YAML",
                        &p.and_then(|profile| fs::read_to_string(&profile.file).ok())
                            .unwrap_or_default(),
                        Kind::Multiline,
                    ),
                    Field::new(
                        "name",
                        "名称",
                        p.map(|p| p.name.as_str()).unwrap_or(""),
                        Kind::Text,
                    ),
                    Field::new(
                        "proxy",
                        "下载代理（可留空）",
                        p.and_then(|p| p.proxy.as_deref()).unwrap_or(""),
                        Kind::Text,
                    ),
                    Field::new(
                        "interval",
                        "更新间隔 / 分钟（0 关闭）",
                        &interval,
                        Kind::Number,
                    ),
                    Field::new("local_file", "导入本地文件（可留空）", "", Kind::Text),
                ],
                SaveTarget::Profile(index),
            );
        } else {
            let item = index.and_then(|i| self.state.enhancements.get(i));
            self.form(
                "配置增强 · 执行用户编写的脚本",
                vec![
                    Field::new(
                        "name",
                        "名称",
                        item.map(|e| e.name.as_str()).unwrap_or(""),
                        Kind::Text,
                    ),
                    Field::new(
                        "kind",
                        "类型",
                        item.map(|e| e.kind.as_str()).unwrap_or("YAML"),
                        Kind::Choice(&["YAML", "JavaScript"]),
                    ),
                    Field::new(
                        "content",
                        "内容",
                        item.map(|e| e.content.as_str()).unwrap_or(""),
                        Kind::Multiline,
                    ),
                ],
                SaveTarget::Enhancement(index),
            );
        }
    }
    pub fn validate_live_form(&self, fields: &[Field], target: &SaveTarget) -> Result<(), String> {
        if matches!(
            target,
            SaveTarget::TunServicePassword | SaveTarget::UninstallTunServicePassword
        ) && fields
            .iter()
            .find(|field| field.key == "system_password")
            .is_none_or(|field| field.value.is_empty())
        {
            return Err("请输入系统密码".into());
        }
        for f in fields {
            if f.key == "name" && f.value.trim().is_empty() {
                return Err("名称不能为空".into());
            }
            if matches!(f.kind, Kind::Number) {
                let n = f
                    .value
                    .parse::<u64>()
                    .map_err(|_| format!("{}需要非负整数", f.label))?;
                if f.key.ends_with("_port") && n > u64::from(u16::MAX) {
                    return Err(format!("{}不能大于 65535", f.label));
                }
                if f.key == "mixed_port" && n == 0 {
                    return Err("混合代理端口应在 1–65535".into());
                }
                if f.key == "refresh" && n < 100 {
                    return Err("刷新间隔不能小于 100 毫秒".into());
                }
            }
            if f.key == "url"
                && !f.value.is_empty()
                && !url::Url::parse(&f.value).is_ok_and(|u| matches!(u.scheme(), "http" | "https"))
            {
                return Err("订阅 URL 无效".into());
            }
        }
        Ok(())
    }
    pub fn backup_key(&mut self, key: crossterm::event::KeyCode, selected: usize) {
        use crate::backup::BackupCommand as B;
        let live = self.live.as_ref().unwrap();
        let remote = live.backups_remote;
        let length = live.backups.len();
        let vim = self.state.value("vim") == "开启";
        match key {
            crossterm::event::KeyCode::Up => {
                self.modal = Some(crate::app::Modal::Backups {
                    selected: selected.saturating_sub(1),
                })
            }
            crossterm::event::KeyCode::Char('k') if vim => {
                self.modal = Some(crate::app::Modal::Backups {
                    selected: selected.saturating_sub(1),
                })
            }
            crossterm::event::KeyCode::Down => {
                self.modal = Some(crate::app::Modal::Backups {
                    selected: (selected + 1).min(length.saturating_sub(1)),
                })
            }
            crossterm::event::KeyCode::Char('j') if vim => {
                self.modal = Some(crate::app::Modal::Backups {
                    selected: (selected + 1).min(length.saturating_sub(1)),
                })
            }
            crossterm::event::KeyCode::Left
            | crossterm::event::KeyCode::Right
            | crossterm::event::KeyCode::Tab => {
                self.modal = Some(crate::app::Modal::Backups { selected: 0 });
                self.queue_core(Command::Backup(B::List { remote: !remote }));
            }
            crossterm::event::KeyCode::Char('b') => self.queue_core(Command::Backup(B::Create)),
            crossterm::event::KeyCode::Char('e') => {
                let sections = settings::sections();
                let id = sections
                    .iter()
                    .position(|s| s.name == "备份与恢复")
                    .unwrap();
                let fields = sections[id]
                    .fields
                    .iter()
                    .map(|f| Field::from_spec(f, self.state.value(f.key)))
                    .collect();
                self.form("备份与 WebDAV", fields, SaveTarget::Settings(id));
            }
            crossterm::event::KeyCode::Enter
            | crossterm::event::KeyCode::Char('d')
            | crossterm::event::KeyCode::Char('u')
                if selected < length =>
            {
                let file = live.backups[selected].file.clone();
                let command = match key {
                    crossterm::event::KeyCode::Enter => B::Restore { file, remote },
                    crossterm::event::KeyCode::Char('d') => B::Delete { file, remote },
                    _ => B::Upload(file),
                };
                self.confirm(
                    "确认备份操作",
                    "执行所选操作？恢复会替换订阅、增强脚本和设置。",
                    Confirm::LiveBackup(command),
                );
            }
            _ => {}
        }
    }
    fn proxy_url(&self) -> Option<String> {
        let host = url::Url::parse(&self.live.as_ref()?.endpoint)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .unwrap_or("127.0.0.1".into());
        let host = if host.contains(':') && !host.starts_with('[') {
            format!("[{host}]")
        } else {
            host
        };
        for (key, scheme) in [
            ("mixed_port", "http"),
            ("http_port", "http"),
            ("socks_port", "socks5h"),
        ] {
            if let Ok(port) = self.state.value(key).parse::<u16>() {
                if port > 0 {
                    return Some(format!("{scheme}://{host}:{port}"));
                }
            }
        }
        None
    }
    fn detect_live(&mut self, indices: Vec<usize>) {
        if let Some(proxy) = self.proxy_url() {
            self.queue_core(Command::Extra(crate::extras::ExtraCommand::Detect {
                proxy,
                indices,
            }));
        } else {
            self.status = "没有可用的代理监听端口".into();
        }
    }
    fn export_live(&mut self) {
        let path = self
            .data_dir
            .join("reports")
            .join(if self.page == Page::Logs {
                "logs.txt"
            } else {
                "diagnostics.json"
            });
        let text = if self.page == Page::Logs {
            self.rows()
                .iter()
                .map(|r| r.cells.join(" "))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            let live = self.live.as_ref().unwrap();
            serde_json::to_string_pretty(&json!({"app":env!("CARGO_PKG_VERSION"),"core":live.version,"connected":live.connected,"nodes":self.state.nodes.len(),"groups":self.state.groups.len(),"rules":self.state.rules.len(),"connections":self.state.connections.len(),"mode":self.state.mode,"managed":live.managed.is_some()})).unwrap()
        };
        self.status = match subscriptions::private_write(&path, text.as_bytes()) {
            Ok(()) => format!("已导出到 {}", path.display()),
            Err(_) => "导出失败".into(),
        };
    }
    pub fn confirm_live(&mut self, target: &Confirm) -> bool {
        match target {
            Confirm::CoreUpgrade => {
                self.status = format!(
                    "mihomo v{} 由应用发行包管理",
                    crate::core_manager::MIHOMO_VERSION
                )
            }
            Confirm::TunService => self.tun_password_form(),
            Confirm::UninstallTunService => self.tun_uninstall_password_form(),
            Confirm::LiveBackup(command) => self.queue_core(Command::Backup(command.clone())),
            Confirm::Profile(i) => {
                self.workspace_command(crate::workspace::WorkspaceCommand::Delete(*i))
            }
            Confirm::Enhancement(i) => {
                self.workspace_command(crate::workspace::WorkspaceCommand::DeleteEnhancement(*i))
            }
            Confirm::CoreConnection(id) => self.queue_core(Command::Close(Some(id.clone()))),
            Confirm::Rule(i) => {
                self.workspace_command(crate::workspace::WorkspaceCommand::EditRule {
                    index: Some(self.live.as_ref().unwrap().rule_indices[*i]),
                    rule: None,
                })
            }
            Confirm::AllConnections => self.queue_core(Command::Close(None)),
            _ => self.status = "当前确认操作不支持真实模式".into(),
        }
        true
    }
    pub fn save_live_form(&mut self, fields: &[Field], target: &SaveTarget) {
        let live = self.live.as_ref().unwrap();
        let offline_safe = fields.iter().all(|f| {
            UI_KEYS.contains(&f.key.as_str())
                || ["service", "auto_launch", "start_script", "silent"].contains(&f.key.as_str())
        });
        if !offline_safe && (live.is_pending() || !live.connected) {
            if let Some(crate::app::Modal::Form { error, .. }) = &mut self.modal {
                *error = if live.is_pending() {
                    "上一项操作尚未完成，请稍后使用保存按钮重试"
                } else {
                    "内核未连接，输入已保留"
                }
                .into();
            }
            return;
        }

        let get = |key: &str| {
            fields
                .iter()
                .find(|f| f.key == key)
                .map(|f| f.value.clone())
                .unwrap_or_default()
        };
        use crate::workspace::WorkspaceCommand as W;
        let command = match target {
            SaveTarget::Profile(index) => {
                let text = if !get("local_file").is_empty() {
                    match fs::read_to_string(get("local_file")) {
                        Ok(s) if s.len() <= 8 * 1024 * 1024 => s,
                        _ => {
                            if let Some(crate::app::Modal::Form { error, .. }) = &mut self.modal {
                                *error = "本地文件读取失败或超过 8 MiB".into();
                            }
                            self.status = "本地文件读取失败或超过 8 MiB".into();
                            return;
                        }
                    }
                } else {
                    get("content")
                };
                let content = if !text.trim().is_empty() {
                    Some(text)
                } else {
                    None
                };
                if get("url").is_empty() && content.is_none() {
                    if let Some(crate::app::Modal::Form { error, .. }) = &mut self.modal {
                        *error = "本地配置需要 YAML 内容或文件路径".into();
                    }
                    self.status = "本地配置需要 YAML 内容或文件路径".into();
                    return;
                }
                Some(W::PutProfile {
                    index: *index,
                    name: get("name"),
                    url: get("url"),
                    proxy: if get("proxy").is_empty() {
                        None
                    } else {
                        Some(get("proxy"))
                    },
                    content,
                    interval: get("interval").parse().unwrap_or(0),
                })
            }
            SaveTarget::ProfileContent(index) => {
                let p = &self.live.as_ref().unwrap().profiles[*index];
                let interval = self
                    .live
                    .as_ref()
                    .unwrap()
                    .workspace
                    .schedules
                    .get(&p.file.to_string_lossy().into_owned())
                    .map(|s| s.interval_minutes)
                    .unwrap_or(0);
                Some(W::PutProfile {
                    index: Some(*index),
                    name: p.name.clone(),
                    url: p.url.clone(),
                    proxy: p.proxy.clone(),
                    content: Some(get("content")),
                    interval,
                })
            }
            SaveTarget::Rule(index) => {
                let kind = match get("kind").as_str() {
                    "Domain" => "DOMAIN".into(),
                    "DomainSuffix" => "DOMAIN-SUFFIX".into(),
                    "DomainKeyword" => "DOMAIN-KEYWORD".into(),
                    "GeoIP" => "GEOIP".into(),
                    "IPCIDR" => "IP-CIDR".into(),
                    "RuleSet" => "RULE-SET".into(),
                    "Match" => "MATCH".into(),
                    value => value.to_ascii_uppercase(),
                };
                let rule = if kind == "MATCH" {
                    format!("MATCH,{}", get("target"))
                } else {
                    format!("{},{},{}", kind, get("payload"), get("target"))
                };
                Some(W::EditRule {
                    index: index.map(|i| self.live.as_ref().unwrap().rule_indices[i]),
                    rule: Some(rule),
                })
            }
            SaveTarget::Enhancement(index) => Some(W::PutEnhancement {
                index: *index,
                item: Enhancement {
                    name: get("name"),
                    kind: get("kind"),
                    content: get("content"),
                    enabled: index
                        .and_then(|i| self.state.enhancements.get(i))
                        .map(|e| e.enabled)
                        .unwrap_or(true),
                },
            }),
            _ => None,
        };
        if let Some(command) = command {
            self.modal = None;
            self.workspace_command(command);
            return;
        }
        if !matches!(target, SaveTarget::Settings(_)) {
            self.status = "此表单尚未接入".into();
            return;
        }
        let network = fields.iter().any(|f| !UI_KEYS.contains(&f.key.as_str()));
        if network && self.live.as_ref().unwrap().managed.is_some() {
            self.modal = None;
            self.workspace_command(W::Settings(
                fields
                    .iter()
                    .map(|f| (f.key.clone(), f.value.clone()))
                    .collect(),
            ));
            return;
        }
        let mut patch = serde_json::Map::new();
        for f in fields {
            match f.key.as_str() {
                "ipv6" | "unified_delay" => {
                    patch.insert(
                        if f.key == "ipv6" {
                            "ipv6"
                        } else {
                            "unified-delay"
                        }
                        .into(),
                        json!(f.value == "开启"),
                    );
                }
                "log_level" => {
                    patch.insert("log-level".into(), json!(f.value));
                }
                key if UI_KEYS.contains(&key) => {
                    self.state.settings.insert(f.key.clone(), f.value.clone());
                }
                _ => {}
            }
        }
        self.sync_language();
        self.modal = None;
        if patch.is_empty() {
            self.note("界面偏好已保存");
        } else {
            self.queue_core(Command::Patch(Value::Object(patch)));
        }
    }
    fn runtime_live(&mut self) {
        fn redact(value: &mut serde_yaml_ng::Value) {
            match value {
                serde_yaml_ng::Value::Mapping(map) => {
                    for (key, value) in map.iter_mut() {
                        let key = key.as_str().unwrap_or("").to_ascii_lowercase();
                        if [
                            "secret",
                            "password",
                            "uuid",
                            "private-key",
                            "authentication",
                            "token",
                            "authorization",
                            "cookie",
                        ]
                        .contains(&key.as_str())
                        {
                            *value = "[hidden]".into();
                        } else if key == "url" {
                            if let Some(text) = value.as_str() {
                                if let Ok(url) = url::Url::parse(text) {
                                    *value =
                                        format!("{}/…", url.origin().ascii_serialization()).into();
                                }
                            }
                        } else {
                            redact(value);
                        }
                    }
                }
                serde_yaml_ng::Value::Sequence(values) => {
                    for value in values {
                        redact(value);
                    }
                }
                _ => {}
            }
        }
        let live = self.live.as_ref().unwrap();
        let mut value = if live.managed.is_some() {
            fs::read_to_string(self.data_dir.join("core/config.yaml"))
                .ok()
                .and_then(|s| serde_yaml_ng::from_str(&s).ok())
                .unwrap_or(serde_yaml_ng::Value::Null)
        } else {
            serde_yaml_ng::to_value(&live.config).unwrap_or_default()
        };
        redact(&mut value);
        self.detail(
            "当前配置 · 认证信息已隐藏",
            serde_yaml_ng::to_string(&value).unwrap_or_default(),
        );
    }
}

impl App {
    pub fn check_application_updates(&mut self) {
        if matches!(
            self.application_update.phase,
            crate::updater::Phase::Installed(_)
        ) {
            self.status = "已安装更新，请重启生效".into();
            return;
        }
        if self.application_update.phase.busy() {
            return;
        }
        if let Some(live) = &mut self.live {
            self.application_update.phase = crate::updater::Phase::Checking;
            self.status = "正在检查更新…".into();
            live.outbox
                .push(Command::ApplicationUpdate(crate::updater::Command::Check));
        } else {
            self.status = "演示模式不下载应用更新".into();
        }
    }
    pub fn update_application(&mut self) {
        use crate::updater::{Command as UpdateCommand, Phase};
        if self.application_update.phase.busy() {
            return;
        }
        if self.live.is_none() {
            self.status = "演示模式不下载应用更新".into();
            return;
        }
        if matches!(self.application_update.phase, Phase::Installed(_)) {
            self.restart_app = true;
            self.quit = true;
        } else if let Some(version) = self.application_update.latest.clone() {
            self.application_update.phase = Phase::Downloading {
                received: 0,
                total: None,
            };
            self.live
                .as_mut()
                .unwrap()
                .outbox
                .push(Command::ApplicationUpdate(UpdateCommand::Install(version)));
        } else {
            self.check_application_updates();
        }
    }
    fn handle_application_update(&mut self, event: crate::updater::Event) {
        use crate::updater::{Event, Phase};
        match event {
            Event::Checked(result) => match result {
                Ok(Some(version))
                    if version > semver::Version::parse(env!("CARGO_PKG_VERSION")).unwrap() =>
                {
                    self.status = format!("发现新版本 v{version}，按 Enter 立即更新");
                    self.application_update.latest = Some(version);
                    self.application_update.phase = Phase::Available;
                }
                Ok(_) => {
                    self.application_update.latest = None;
                    self.application_update.phase = Phase::Idle;
                    self.status = "当前已是最新版本".into();
                }
                Err(error) => {
                    self.status = format!("更新失败：{error}");
                    self.application_update.phase = Phase::Failed(error);
                }
            },
            Event::Progress(phase) => self.application_update.phase = phase,
            Event::Finished(result) => {
                self.application_update.phase = match result {
                    Ok(path) => {
                        self.status = "已安装更新，请重启生效".into();
                        Phase::Installed(path)
                    }
                    Err(error) => {
                        self.status = format!("更新失败：{error}");
                        Phase::Failed(error)
                    }
                };
            }
        }
        if !self.application_update.visible() && self.home_focus == crate::app::HomeFocus::Update {
            self.home_focus = crate::app::HomeFocus::Controls;
        }
    }
}

impl App {
    pub fn default_proxy_group(&self) -> usize {
        let groups = &self.state.groups;
        if self.state.mode == 1 {
            return groups.iter().position(|g| g.name == "GLOBAL").unwrap_or(0);
        }
        let rule_group = self
            .state
            .rules
            .iter()
            .rev()
            .filter(|rule| rule.enabled)
            .filter(|rule| rule.kind.eq_ignore_ascii_case("MATCH"))
            .chain(self.state.rules.iter().filter(|rule| rule.enabled))
            .find_map(|rule| {
                groups
                    .iter()
                    .position(|group| group.name == rule.target && group.name != "GLOBAL")
            });
        rule_group
            .or_else(|| groups.iter().position(|group| group.name != "GLOBAL"))
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod pending_tests {
    use super::*;

    fn live_app() -> App {
        let mut app = App::new_live(
            PathBuf::from("/tmp/pending-fixture"),
            "http://127.0.0.1:9090".into(),
            vec![],
            0,
            None,
        )
        .unwrap();
        let snap = Snapshot {
            version: "v1.19.35".into(),
            config: json!({"mode":"rule","mixed-port":7890,"log-level":"info"}),
            proxies: json!({"proxies":{
                "Main":{"type":"Selector","all":["JP-01","SG-01"],"now":"JP-01"},
                "JP-01":{"type":"Shadowsocks","history":[{"delay":42}]},
                "SG-01":{"type":"Shadowsocks","history":[{"delay":65}]}
            }}),
            rules: json!({"rules":[{"index":5,"type":"DOMAIN-SUFFIX","payload":"example.com","proxy":"Main"}]}),
            providers: json!({"providers":{"geo":{"behavior":"domain","ruleCount":10,"vehicleType":"HTTP","updatedAt":"now"}}}),
            connections: json!({"downloadTotal":0,"uploadTotal":0,"connections":[]}),
        };
        app.handle_core(CoreEvent::Snapshot(Box::new(snap)));
        app
    }

    #[test]
    fn utc_timestamp_formatter_handles_zero_and_calendar_dates() {
        assert_eq!(format_timestamp_utc(0), "已下载");
        assert_eq!(format_timestamp_utc(86_400), "1970-01-02 00:00 UTC");
        assert_eq!(format_timestamp_utc(951_827_640), "2000-02-29 12:34 UTC");
        assert_eq!(format_timestamp_utc(1_709_251_200), "2024-03-01 00:00 UTC");
    }

    #[test]
    fn pending_view_and_inline_busy_helpers_track_operations_and_completion() {
        let mut app = live_app();
        assert!(!app.is_animating());
        assert!(app.pending_view().is_none());

        app.queue_core(Command::Select {
            group: "Main".into(),
            node: "SG-01".into(),
        });
        assert!(app.is_animating());
        assert!(app.is_node_switching("Main", "SG-01"));
        assert!(!app.is_node_switching("Main", "JP-01"));
        let view = app.pending_view().unwrap();
        assert_eq!(view.kind, PendingKind::SelectNode);
        assert_eq!(view.spinner, SPINNER_FRAMES[0]);
        assert!(view.summary.contains("SG-01"));

        app.handle_core(CoreEvent::Completed(Ok(())));
        assert!(!app.is_animating());
        assert!(app.pending_view().is_none());
        assert!(app.status.contains("SG-01"));

        app.queue_core(Command::Delay {
            group: "Main".into(),
            url: "https://example.com".into(),
            timeout: 3000,
        });
        assert!(app.is_group_busy("Main"));
        app.handle_core(CoreEvent::Completed(Ok(())));
        assert!(!app.is_group_busy("Main"));

        app.queue_core(Command::DisableRule {
            index: 5,
            disabled: true,
        });
        assert!(app.is_rule_busy(0));
        app.handle_core(CoreEvent::Completed(Ok(())));
        assert!(!app.is_rule_busy(0));

        app.queue_core(Command::UpdateProvider("geo".into()));
        assert!(app.is_provider_busy("geo"));
        app.handle_core(CoreEvent::Completed(Ok(())));

        // Legacy fallback when tests set live.pending = true directly.
        app.live.as_mut().unwrap().pending = true;
        assert!(app.is_animating());
        assert_eq!(app.pending_view().unwrap().kind, PendingKind::Generic);
        app.live.as_mut().unwrap().pending = false;

        // RestartCore priority.
        app.restart_core = true;
        assert!(app.is_animating());
        assert!(app.is_home_row_busy(1));
        assert_eq!(app.pending_view().unwrap().kind, PendingKind::RestartCore);
        app.restart_core = false;
    }

    #[test]
    fn completed_event_preserves_extra_and_backup_status_messages() {
        let mut app = live_app();
        app.queue_core(Command::Extra(crate::extras::ExtraCommand::Open(
            "https://example.com".into(),
        )));
        app.handle_core(CoreEvent::Extra(crate::extras::ExtraResult::Opened));
        app.handle_core(CoreEvent::Completed(Ok(())));
        assert_eq!(app.status, "已请求打开");

        app.queue_core(Command::Backup(crate::backup::BackupCommand::Create));
        app.handle_core(CoreEvent::Backups(crate::backup::BackupResult {
            items: vec![],
            remote: false,
            restored: None,
            message: "备份已创建：backup-1.cvt".into(),
        }));
        app.handle_core(CoreEvent::Completed(Ok(())));
        assert_eq!(app.status, "备份已创建：backup-1.cvt");
    }

    #[test]
    fn hidden_logs_and_unchanged_status_do_not_request_redraw() {
        let mut app = live_app();
        assert_eq!(app.page, Page::Home);
        assert!(!app.handle_log(LogEvent::Entry {
            level: "DEBUG".into(),
            message: "bg log".into(),
        }));
        app.navigate(Page::Logs);
        assert!(app.handle_log(LogEvent::Entry {
            level: "INFO".into(),
            message: "visible log".into(),
        }));
        app.paused = true;
        assert!(!app.handle_log(LogEvent::Entry {
            level: "INFO".into(),
            message: "paused log".into(),
        }));
        assert!(app.handle_core(CoreEvent::ServiceStatus("active".into())));
        assert!(!app.handle_core(CoreEvent::ServiceStatus("active".into())));
        assert!(app.handle_core(CoreEvent::SystemProxyStatus("开启".into())));
        assert!(!app.handle_core(CoreEvent::SystemProxyStatus("开启".into())));
    }

    #[test]
    fn save_live_form_routes_profile_file_errors_into_modal_error() {
        let mut app = live_app();
        let fields = vec![
            Field::new("url", "订阅文件链接", "", Kind::Text),
            Field::new("content", "订阅配置 YAML", "", Kind::Multiline),
            Field::new("name", "名称", "Local", Kind::Text),
            Field::new("interval", "更新间隔", "0", Kind::Number),
            Field::new("local_file", "本地文件", "", Kind::Text),
        ];
        app.form("添加订阅", fields.clone(), SaveTarget::Profile(None));
        app.save_live_form(&fields, &SaveTarget::Profile(None));
        assert!(matches!(
            &app.modal,
            Some(crate::app::Modal::Form { error, .. }) if error.contains("YAML")
        ));
    }
}
