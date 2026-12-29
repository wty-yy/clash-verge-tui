use anyhow::{anyhow, bail, Context, Result};
use futures_util::{future::join_all, StreamExt};
use reqwest::{Client, Method, Response};
use serde_json::{json, Value};
use std::{
    collections::{BTreeSet, VecDeque},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc,
    },
    thread,
    time::Duration,
};
use tokio::sync::{mpsc as async_mpsc, watch};
use url::Url;
use zeroize::Zeroize;

fn nested_auto_groups(
    proxies: &serde_json::Map<String, Value>,
    root: &str,
) -> Vec<(String, Option<String>)> {
    let mut visited = BTreeSet::from([root.to_string()]);
    let mut queue = VecDeque::from([root.to_string()]);
    let mut groups = Vec::new();
    while let Some(current) = queue.pop_front() {
        let Some(members) = proxies
            .get(&current)
            .and_then(|entry| entry["all"].as_array())
        else {
            continue;
        };
        for member in members.iter().filter_map(Value::as_str) {
            if !visited.insert(member.to_string()) {
                continue;
            }
            let Some(entry) = proxies.get(member) else {
                continue;
            };
            if entry["all"].is_array() {
                if matches!(
                    entry["type"].as_str(),
                    Some("URLTest" | "Fallback" | "LoadBalance" | "Smart")
                ) {
                    let test_url = entry["testUrl"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    groups.push((member.to_string(), test_url));
                }
                queue.push_back(member.to_string());
            }
        }
    }
    groups
}

#[derive(Clone)]
pub struct SecretInput(String);
impl SecretInput {
    pub fn new(value: String) -> Self {
        Self(value)
    }
    pub fn expose(&self) -> &str {
        &self.0
    }
}
impl std::fmt::Debug for SecretInput {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("<redacted>")
    }
}
impl Drop for SecretInput {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

#[derive(Clone)]
pub struct CoreClient {
    client: Client,
    endpoint: Url,
    secret: String,
}
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub version: String,
    pub config: Value,
    pub proxies: Value,
    pub rules: Value,
    pub providers: Value,
    pub connections: Value,
}
#[derive(Clone, Debug)]
pub enum Command {
    Refresh,
    ApplicationUpdate(crate::updater::Command),
    Workspace(crate::workspace::WorkspaceCommand),
    Backup(crate::backup::BackupCommand),
    Extra(crate::extras::ExtraCommand),
    ImportProfile {
        request: u64,
        url: String,
        proxy: Option<String>,
    },
    UninstallTunService {
        password: SecretInput,
    },
    InstallTunService {
        password: SecretInput,
    },
    Upgrade {
        kind: String,
        channel: Option<String>,
    },
    Unfix(String),
    PollEvery(u64),
    Select {
        group: String,
        node: String,
    },
    Mode(String),
    Close(Option<String>),
    Delay {
        group: String,
        url: String,
        timeout: u32,
    },
    DisableRule {
        index: usize,
        disabled: bool,
    },
    UpdateProvider(String),
    Patch(Value),
    Reload(String),
}
#[derive(Debug)]
pub enum CoreEvent {
    ApplicationUpdate(crate::updater::Event),
    Snapshot(Box<Snapshot>),
    Workspace(Box<crate::workspace::WorkspaceSnapshot>),
    WorkspaceRestart(Box<crate::workspace::WorkspaceSnapshot>),
    Offline(String),
    SystemProxyStatus(String),
    ServiceStatus(String),
    Backups(crate::backup::BackupResult),
    Extra(crate::extras::ExtraResult),
    ProfileImported {
        request: u64,
        result: Result<crate::subscriptions::FetchedProfile, String>,
    },
    TunServiceInstalled(Result<(), String>),
    TunServiceUninstalled(Result<(), String>),
    BackgroundNotice(String),
    Completed(Result<(), String>),
}
#[derive(Debug)]
pub enum LogEvent {
    Entry { level: String, message: String },
    Status(String),
}

impl CoreClient {
    pub fn new(endpoint: &str, secret: String) -> Result<Self> {
        let mut endpoint = Url::parse(endpoint).map_err(|_| anyhow!("控制器地址无效"))?;
        let mut socket = None;
        if endpoint.scheme() == "unix" {
            endpoint = Url::parse(&endpoint.as_str().replacen("unix:", "file:", 1))
                .map_err(|_| anyhow!("Unix socket 地址无效"))?;
            socket = Some(
                endpoint
                    .to_file_path()
                    .map_err(|_| anyhow!("Unix socket 需要绝对路径"))?,
            );
            endpoint = Url::parse("http://localhost").unwrap();
        }
        if !matches!(endpoint.scheme(), "http" | "https")
            || endpoint.host_str().is_none()
            || !endpoint.username().is_empty()
            || endpoint.password().is_some()
            || endpoint.query().is_some()
            || endpoint.fragment().is_some()
        {
            bail!("控制器地址需为 http(s) URL；密钥请使用文件或环境变量传入");
        }
        let mut builder = Client::builder()
            .no_proxy()
            .connect_timeout(Duration::from_secs(3))
            .redirect(reqwest::redirect::Policy::none());
        #[cfg(unix)]
        if let Some(socket) = socket {
            builder = builder.unix_socket(socket);
        }
        #[cfg(not(unix))]
        if socket.is_some() {
            bail!("当前系统不支持 Unix socket");
        }
        let client = builder.build()?;
        Ok(Self {
            client,
            endpoint,
            secret,
        })
    }
    pub fn endpoint(&self) -> String {
        self.endpoint.to_string()
    }
    fn url(&self, segments: &[&str]) -> Url {
        let mut url = self.endpoint.clone();
        url.path_segments_mut()
            .unwrap()
            .pop_if_empty()
            .extend(segments);
        url
    }
    async fn request(
        &self,
        method: Method,
        segments: &[&str],
        body: Option<Value>,
        query: &[(&str, String)],
        timeout: Duration,
    ) -> Result<Response> {
        let mut req = self
            .client
            .request(method, self.url(segments))
            .query(query)
            .timeout(timeout);
        if !self.secret.is_empty() {
            req = req.bearer_auth(&self.secret);
        }
        if let Some(body) = body {
            req = req.json(&body);
        }
        let response = req
            .send()
            .await
            .map_err(|e| anyhow!("控制器请求失败：{}", e.without_url()))?;
        if !response.status().is_success() {
            bail!("控制器 HTTP {}", response.status().as_u16());
        }
        Ok(response)
    }
    pub async fn get(&self, path: &[&str]) -> Result<Value> {
        let response = self
            .request(Method::GET, path, None, &[], Duration::from_secs(5))
            .await?;
        let bytes = response
            .bytes()
            .await
            .map_err(|_| anyhow!("读取控制器响应失败"))?;
        serde_json::from_slice(&bytes).map_err(|_| anyhow!("控制器返回了无效 JSON"))
    }
    pub async fn snapshot(&self) -> Result<Snapshot> {
        let version = self.get(&["version"]).await?;
        let (mut config, proxies, connections, rules, providers) = tokio::try_join!(
            self.get(&["configs"]),
            self.get(&["proxies"]),
            self.get(&["connections"]),
            self.get(&["rules"]),
            self.get(&["providers", "rules"]),
        )?;
        if !config.is_object()
            || !proxies["proxies"].is_object()
            || !rules["rules"].is_array()
            || !providers["providers"].is_object()
            || !connections.is_object()
        {
            bail!("控制器响应结构不兼容");
        }
        if let Some(config) = config.as_object_mut() {
            config.remove("secret");
            config.remove("authentication");
        }
        Ok(Snapshot {
            version: version["version"].as_str().unwrap_or("unknown").into(),
            config,
            proxies,
            rules,
            providers,
            connections,
        })
    }
    pub async fn execute(&self, command: &Command) -> Result<()> {
        let timeout = Duration::from_secs(10);
        match command {
            Command::Refresh => {}
            Command::Workspace(_)
            | Command::Backup(_)
            | Command::Extra(_)
            | Command::ImportProfile { .. }
            | Command::InstallTunService { .. }
            | Command::UninstallTunService { .. }
            | Command::PollEvery(_) => bail!("工作区命令必须由后台工作线程处理"),
            Command::Upgrade { kind, channel } => {
                let path = match kind.as_str() {
                    "core" => vec!["upgrade"],
                    "geo" => vec!["upgrade", "geo"],
                    "ui" => vec!["upgrade", "ui"],
                    _ => bail!("未知更新类型"),
                };
                let query = channel
                    .as_ref()
                    .map(|s| vec![("channel", s.clone())])
                    .unwrap_or_default();
                self.request(Method::POST, &path, None, &query, Duration::from_secs(300))
                    .await?;
            }
            Command::Unfix(group) => {
                self.request(
                    Method::DELETE,
                    &["proxies", group],
                    None,
                    &[],
                    Duration::from_secs(10),
                )
                .await?;
            }
            Command::Select { group, node } => {
                self.request(
                    Method::PUT,
                    &["proxies", group],
                    Some(json!({"name":node})),
                    &[],
                    timeout,
                )
                .await?;
            }
            Command::Mode(mode) => {
                self.request(
                    Method::PATCH,
                    &["configs"],
                    Some(json!({"mode":mode})),
                    &[],
                    timeout,
                )
                .await?;
            }
            Command::Close(id) => {
                let mut path = vec!["connections"];
                if let Some(id) = id {
                    path.push(id);
                }
                self.request(Method::DELETE, &path, None, &[], timeout)
                    .await?;
            }
            Command::Delay {
                group,
                url,
                timeout: ms,
            } => {
                let nested = self
                    .get(&["proxies"])
                    .await
                    .ok()
                    .and_then(|value| {
                        value["proxies"]
                            .as_object()
                            .map(|proxies| nested_auto_groups(proxies, group))
                    })
                    .unwrap_or_default();
                let mut any_ok = false;
                let mut last_err = None;
                if !nested.is_empty() {
                    let jobs = nested.into_iter().map(|(child, child_url)| {
                        let test_url = if !url.is_empty() {
                            url.clone()
                        } else {
                            child_url.unwrap_or_default()
                        };
                        async move {
                            self.request(
                                Method::GET,
                                &["group", &child, "delay"],
                                None,
                                &[("url", test_url), ("timeout", ms.to_string())],
                                Duration::from_millis(u64::from(*ms) + 10000),
                            )
                            .await
                        }
                    });
                    for result in join_all(jobs).await {
                        match result {
                            Ok(_) => any_ok = true,
                            Err(err) => last_err = Some(err),
                        }
                    }
                }
                match self
                    .request(
                        Method::GET,
                        &["group", group, "delay"],
                        None,
                        &[("url", url.clone()), ("timeout", ms.to_string())],
                        Duration::from_millis(u64::from(*ms) + 10000),
                    )
                    .await
                {
                    Ok(_) => {}
                    Err(_) if any_ok => {}
                    Err(err) => return Err(last_err.unwrap_or(err)),
                }
            }
            Command::DisableRule { index, disabled } => {
                self.request(
                    Method::PATCH,
                    &["rules", "disable"],
                    Some(json!({index.to_string():disabled})),
                    &[],
                    timeout,
                )
                .await?;
            }
            Command::UpdateProvider(name) => {
                self.request(
                    Method::PUT,
                    &["providers", "rules", name],
                    None,
                    &[],
                    Duration::from_secs(30),
                )
                .await?;
            }
            Command::ApplicationUpdate(_) => bail!("应用更新由后台任务处理"),
            Command::Patch(config) => {
                self.request(
                    Method::PATCH,
                    &["configs"],
                    Some(config.clone()),
                    &[],
                    timeout,
                )
                .await?;
            }
            Command::Reload(payload) => {
                self.request(
                    Method::PUT,
                    &["configs"],
                    Some(json!({"payload":payload})),
                    &[("force", "true".into())],
                    Duration::from_secs(45),
                )
                .await?;
            }
        }
        Ok(())
    }
    async fn logs(&self, tx: mpsc::SyncSender<LogEvent>, mut stop: watch::Receiver<bool>) {
        loop {
            let mut req = self
                .client
                .get(self.url(&["logs"]))
                .query(&[("level", "debug")]);
            if !self.secret.is_empty() {
                req = req.bearer_auth(&self.secret);
            }
            let response =
                tokio::select! { _=stop.changed()=>return, response=req.send()=>response };
            match response {
                Ok(response) if response.status().is_success() => {
                    let _ = tx.try_send(LogEvent::Status("日志流已连接".into()));
                    let mut stream = response.bytes_stream();
                    let mut buffer = Vec::new();
                    loop {
                        let chunk =
                            tokio::select! {_=stop.changed()=>return, chunk=stream.next()=>chunk};
                        let Some(Ok(chunk)) = chunk else { break };
                        buffer.extend_from_slice(&chunk);
                        if buffer.len() > 1024 * 1024 {
                            buffer.clear();
                            break;
                        }
                        while let Some(end) = buffer.iter().position(|b| *b == b'\n') {
                            let line: Vec<u8> = buffer.drain(..=end).collect();
                            if let Ok(value) = serde_json::from_slice::<Value>(&line) {
                                let level = value["type"]
                                    .as_str()
                                    .or(value["level"].as_str())
                                    .unwrap_or("info")
                                    .to_uppercase();
                                let message = value["payload"]
                                    .as_str()
                                    .or(value["message"].as_str())
                                    .unwrap_or("")
                                    .chars()
                                    .filter(|c| !c.is_control())
                                    .take(8192)
                                    .collect();
                                let _ = tx.try_send(LogEvent::Entry {
                                    level: if level == "WARNING" {
                                        "WARN".into()
                                    } else {
                                        level
                                    },
                                    message,
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
            let _ = tx.try_send(LogEvent::Status("日志流断开，正在重连".into()));
            tokio::select! {_=stop.changed()=>return,_=tokio::time::sleep(Duration::from_secs(2))=>{}}
        }
    }
}

pub struct Worker {
    commands: async_mpsc::Sender<Command>,
    pub events: mpsc::Receiver<CoreEvent>,
    pub logs: mpsc::Receiver<LogEvent>,
    stop: watch::Sender<bool>,
    thread: Option<thread::JoinHandle<()>>,
}
impl Worker {
    pub fn spawn(client: CoreClient) -> Result<Self> {
        Self::spawn_with_workspace(client, None)
    }
    pub fn spawn_with_workspace(
        client: CoreClient,
        workspace: Option<crate::workspace::WorkspaceContext>,
    ) -> Result<Self> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let (commands, mut receiver) = async_mpsc::channel(16);
        let (events_tx, events) = mpsc::channel();
        let (log_tx, logs) = mpsc::sync_channel(300);
        let (stop, mut stopped) = watch::channel(false);
        let log_stop = stopped.clone();
        let thread = thread::Builder::new()
            .name("mihomo-controller".into())
            .spawn(move || {
                runtime.block_on(async move {
                    let log_client = client.clone();
                    let log_task = tokio::spawn(async move {
                        log_client.logs(log_tx, log_stop).await;
                    });
                    let mut interval = tokio::time::interval(Duration::from_secs(1));
                    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                    let mut guard_at = std::time::Instant::now();
                    let mut ticks = 0u64;
                    let mut poll_every = 1u64;
                    let mut delay_at = std::time::Instant::now();
                    let mut auto_delay: Option<tokio::task::JoinHandle<()>> = None;
                    let mut auto_update: Option<tokio::task::JoinHandle<()>> = None;
                    let mut active_cmd: Option<tokio::task::JoinHandle<()>> = None;
                    let mut pending_cmds: VecDeque<(Command, bool)> = VecDeque::new();
                    let mut import_tasks: Vec<tokio::task::JoinHandle<()>> = Vec::new();
                    let mut snapshot_task: Option<tokio::task::JoinHandle<()>> = None;
                    let mut status_task: Option<tokio::task::JoinHandle<()>> = None;
                    let snapshot_gen = Arc::new(AtomicU64::new(0));

                    if let Some(context) = &workspace {
                        if crate::workspace::load(&context.dir).ok().is_some_and(|w| {
                            w.state
                                .preferences
                                .get("auto_check")
                                .is_none_or(|v| v == "开启")
                        }) {
                            let tx = events_tx.clone();
                            let fallback = crate::workspace::local_proxy_url(context, None);
                            auto_update = Some(tokio::spawn(crate::updater::execute_with_proxy(
                                crate::updater::Command::Check,
                                fallback,
                                tx,
                            )));
                        }
                    }

                    let spawn_command = |command: Command, automatic: bool| {
                        let client = client.clone();
                        let workspace = workspace.clone();
                        let events_tx = events_tx.clone();
                        let snapshot_gen = snapshot_gen.clone();
                        tokio::spawn(async move {
                            match command {
                                Command::UninstallTunService { password } => {
                                    let result = if let Some(context) = &workspace {
                                        crate::service::uninstall_tun_service_with_password(
                                            &context.dir,
                                            &password,
                                        )
                                        .await
                                    } else {
                                        Err(anyhow!("TUN 权限服务需要自管工作区"))
                                    };
                                    let _ = events_tx.send(CoreEvent::TunServiceUninstalled(
                                        result.map_err(|error| error.to_string()),
                                    ));
                                }
                                Command::InstallTunService { password } => {
                                    let result = if let Some(context) = &workspace {
                                        crate::service::install_tun_service(
                                            &context.dir,
                                            &password,
                                        )
                                        .await
                                    } else {
                                        Err(anyhow!("TUN 权限服务需要自管工作区"))
                                    };
                                    let _ = events_tx.send(CoreEvent::TunServiceInstalled(
                                        result.map_err(|error| error.to_string()),
                                    ));
                                }
                                Command::Extra(task) => match crate::extras::execute(task).await {
                                    Ok(result) => {
                                        let _ = events_tx.send(CoreEvent::Extra(result));
                                        let _ = events_tx.send(CoreEvent::Completed(Ok(())));
                                    }
                                    Err(error) => {
                                        let _ = events_tx
                                            .send(CoreEvent::Completed(Err(error.to_string())));
                                    }
                                },
                                Command::Backup(task) => {
                                    let result = if let Some(context) = &workspace {
                                        crate::backup::execute(context, &client, task).await
                                    } else {
                                        Err(anyhow!("备份操作需要独立工作区"))
                                    };
                                    match result {
                                        Ok(result) => {
                                            snapshot_gen.fetch_add(1, Ordering::AcqRel);
                                            let _ = events_tx.send(CoreEvent::Backups(result));
                                            let _ = events_tx.send(CoreEvent::Completed(Ok(())));
                                        }
                                        Err(error) => {
                                            let _ = events_tx
                                                .send(CoreEvent::Completed(Err(error.to_string())));
                                        }
                                    }
                                }
                                Command::Workspace(task) => {
                                    let previous_tun = if matches!(
                                        &task,
                                        crate::workspace::WorkspaceCommand::Settings(values)
                                            if values.keys().any(|key| {
                                                crate::network::TUN_SETTING_KEYS
                                                    .contains(&key.as_str())
                                            })
                                    ) {
                                        Some(
                                            workspace
                                                .as_ref()
                                                .and_then(|context| {
                                                    crate::workspace::load(&context.dir).ok()
                                                })
                                                .and_then(|snapshot| {
                                                    snapshot
                                                        .state
                                                        .overrides
                                                        .get(serde_yaml_ng::Value::from("tun"))
                                                        .cloned()
                                                }),
                                        )
                                    } else {
                                        None
                                    };
                                    let result = if let Some(context) = &workspace {
                                        crate::workspace::execute(context, &client, task).await
                                    } else {
                                        Err(anyhow!("此操作需要受管理的工作区"))
                                    };
                                    match result {
                                        Ok(snapshot) => {
                                            snapshot_gen.fetch_add(1, Ordering::AcqRel);
                                            let restart = previous_tun.is_some_and(|previous| {
                                                previous
                                                    != snapshot
                                                        .state
                                                        .overrides
                                                        .get(serde_yaml_ng::Value::from("tun"))
                                                        .cloned()
                                            });
                                            let proxy_state = if let Some(context) = &workspace {
                                                let host = snapshot
                                                    .state
                                                    .preferences
                                                    .get("proxy_host")
                                                    .map(String::as_str)
                                                    .unwrap_or("127.0.0.1");
                                                let port = snapshot
                                                    .state
                                                    .overrides
                                                    .get(serde_yaml_ng::Value::from("mixed-port"))
                                                    .and_then(serde_yaml_ng::Value::as_u64)
                                                    .unwrap_or(context.port as u64)
                                                    as u16;
                                                Some(
                                                    crate::platform::SystemProxy::new(
                                                        context.dir.clone(),
                                                    )
                                                    .status(host, port)
                                                    .await
                                                    .unwrap_or("不可用".into()),
                                                )
                                            } else {
                                                None
                                            };
                                            let _ = events_tx.send(if restart {
                                                CoreEvent::WorkspaceRestart(Box::new(snapshot))
                                            } else {
                                                CoreEvent::Workspace(Box::new(snapshot))
                                            });
                                            if let Some(status) = proxy_state {
                                                let _ = events_tx
                                                    .send(CoreEvent::SystemProxyStatus(status));
                                            }
                                            let _ = events_tx.send(if automatic {
                                                CoreEvent::BackgroundNotice("定时更新完成".into())
                                            } else {
                                                CoreEvent::Completed(Ok(()))
                                            });
                                        }
                                        Err(error) => {
                                            let _ = events_tx.send(if automatic {
                                                CoreEvent::BackgroundNotice(format!(
                                                    "定时更新失败：{error}"
                                                ))
                                            } else {
                                                CoreEvent::Completed(Err(error.to_string()))
                                            });
                                        }
                                    }
                                }
                                command => {
                                    let mut result =
                                        client.execute(&command).await.map_err(|e| e.to_string());
                                    if result.is_ok() && matches!(&command, Command::Select { .. })
                                    {
                                        if let Some(context) = &workspace {
                                            if crate::workspace::load(&context.dir)
                                                .ok()
                                                .is_some_and(|s| {
                                                    s.state
                                                        .preferences
                                                        .get("close_connections")
                                                        .is_some_and(|v| v == "开启")
                                                })
                                            {
                                                result = client
                                                    .execute(&Command::Close(None))
                                                    .await
                                                    .map_err(|e| {
                                                        format!("节点已切换，但关闭连接失败：{e}")
                                                    });
                                            }
                                        }
                                    }
                                    if result.is_err() {
                                        let _ = events_tx.send(CoreEvent::Completed(result));
                                        return;
                                    }
                                    snapshot_gen.fetch_add(1, Ordering::AcqRel);
                                    match client.snapshot().await {
                                        Ok(snapshot) => {
                                            let _ = events_tx
                                                .send(CoreEvent::Snapshot(Box::new(snapshot)));
                                        }
                                        Err(e) => {
                                            let _ = events_tx.send(CoreEvent::Offline(e.to_string()));
                                        }
                                    }
                                    let _ = events_tx.send(CoreEvent::Completed(Ok(())));
                                }
                            }
                        })
                    };

                    loop {
                        tokio::select! {
                            _ = stopped.changed() => break,
                            command = receiver.recv() => {
                                let Some(command) = command else { break };
                                match command {
                                    Command::ApplicationUpdate(task) => {
                                        if auto_update.as_ref().is_none_or(|t| t.is_finished()) {
                                            let fallback = workspace.as_ref().and_then(|ctx| {
                                                crate::workspace::local_proxy_url(ctx, None)
                                            });
                                            auto_update = Some(tokio::spawn(
                                                crate::updater::execute_with_proxy(
                                                    task,
                                                    fallback,
                                                    events_tx.clone(),
                                                ),
                                            ));
                                        }
                                    }
                                    Command::PollEvery(value) => {
                                        poll_every = value.clamp(1, 60);
                                    }
                                    Command::ImportProfile { request, url, proxy } => {
                                        import_tasks.retain(|task| !task.is_finished());
                                        let tx = events_tx.clone();
                                        let fallback = workspace.as_ref().and_then(|ctx| {
                                            crate::workspace::local_proxy_url(ctx, None)
                                        });
                                        import_tasks.push(tokio::spawn(async move {
                                            let source = crate::subscriptions::Source {
                                                name: String::new(),
                                                url,
                                                proxy,
                                            };
                                            let result = crate::subscriptions::fetch_with_fallback(
                                                &source,
                                                fallback.as_deref(),
                                            )
                                            .await
                                            .map_err(|error| error.to_string());
                                            let _ = tx.send(CoreEvent::ProfileImported {
                                                request,
                                                result,
                                            });
                                        }));
                                    }
                                    other => {
                                        if active_cmd.as_ref().is_none_or(|t| t.is_finished())
                                            && pending_cmds.is_empty()
                                        {
                                            active_cmd = Some(spawn_command(other, false));
                                        } else {
                                            pending_cmds.push_back((other, false));
                                        }
                                    }
                                }
                            }
                            _ = async {
                                if let Some(handle) = &mut active_cmd {
                                    let _ = handle.await;
                                } else {
                                    std::future::pending::<()>().await;
                                }
                            } => {
                                active_cmd = pending_cmds
                                    .pop_front()
                                    .map(|(cmd, automatic)| spawn_command(cmd, automatic));
                            }
                            _ = interval.tick() => {
                                ticks += 1;
                                if let Some(context) = &workspace {
                                    if let Ok(state) = crate::workspace::load(&context.dir) {
                                        let prefs = &state.state.preferences;
                                        let guard_delay = prefs
                                            .get("guard_interval")
                                            .and_then(|s| s.parse::<u64>().ok())
                                            .unwrap_or(30)
                                            .max(1);
                                        let run_guard = prefs
                                            .get("system_proxy")
                                            .is_some_and(|s| s == "开启")
                                            && prefs.get("guard").is_none_or(|s| s == "开启")
                                            && guard_at.elapsed() >= Duration::from_secs(guard_delay);
                                        let run_status = ticks.is_multiple_of(3);
                                        if (run_guard || run_status)
                                            && status_task.as_ref().is_none_or(|t| t.is_finished())
                                        {
                                            if run_guard {
                                                guard_at = std::time::Instant::now();
                                            }
                                            let dir = context.dir.clone();
                                            let host = prefs
                                                .get("proxy_host")
                                                .cloned()
                                                .unwrap_or_else(|| "127.0.0.1".into());
                                            let port = state
                                                .state
                                                .overrides
                                                .get(serde_yaml_ng::Value::from("mixed-port"))
                                                .and_then(serde_yaml_ng::Value::as_u64)
                                                .unwrap_or(context.port as u64)
                                                as u16;
                                            let tx = events_tx.clone();
                                            status_task = Some(tokio::spawn(async move {
                                                let proxy =
                                                    crate::platform::SystemProxy::new(dir.clone());
                                                if run_guard {
                                                    let _ = proxy.guard().await;
                                                }
                                                if run_status {
                                                    let status = proxy
                                                        .status(&host, port)
                                                        .await
                                                        .unwrap_or("不可用".into());
                                                    let _ = tx.send(
                                                        CoreEvent::SystemProxyStatus(status),
                                                    );
                                                    let service =
                                                        crate::service::status(&dir).await;
                                                    let _ = tx.send(CoreEvent::ServiceStatus(
                                                        service,
                                                    ));
                                                }
                                            }));
                                        }
                                        if active_cmd.as_ref().is_none_or(|t| t.is_finished())
                                            && pending_cmds.is_empty()
                                            && crate::workspace::has_due(&state)
                                        {
                                            if let Ok(Some(index)) =
                                                crate::workspace::due(&context.dir)
                                            {
                                                active_cmd = Some(spawn_command(
                                                    Command::Workspace(
                                                        crate::workspace::WorkspaceCommand::Refresh(
                                                            index,
                                                        ),
                                                    ),
                                                    true,
                                                ));
                                            }
                                        }
                                        let delay = prefs
                                            .get("delay_interval")
                                            .and_then(|s| s.parse::<u64>().ok())
                                            .unwrap_or(300)
                                            .max(30);
                                        if prefs
                                            .get("auto_delay")
                                            .is_some_and(|v| v == "开启")
                                            && delay_at.elapsed() >= Duration::from_secs(delay)
                                            && auto_delay.as_ref().is_none_or(|t| t.is_finished())
                                        {
                                            delay_at = std::time::Instant::now();
                                            let api = client.clone();
                                            let tx = events_tx.clone();
                                            let test_url = prefs
                                                .get("test_url")
                                                .cloned()
                                                .unwrap_or(
                                                    "https://www.gstatic.com/generate_204".into(),
                                                );
                                            auto_delay = Some(tokio::spawn(async move {
                                                if let Ok(value) = api.get(&["proxies"]).await {
                                                    if let Some(proxies) =
                                                        value["proxies"].as_object()
                                                    {
                                                        let has_non_global = proxies.iter().any(
                                                            |(name, group)| {
                                                                name != "GLOBAL"
                                                                    && !group["hidden"]
                                                                        .as_bool()
                                                                        .unwrap_or(false)
                                                                    && group["type"].as_str()
                                                                        == Some("Selector")
                                                            },
                                                        );
                                                        for (name, group) in proxies {
                                                            if group["type"].as_str()
                                                                == Some("Selector")
                                                                && !group["hidden"]
                                                                    .as_bool()
                                                                    .unwrap_or(false)
                                                                && (!has_non_global
                                                                    || name != "GLOBAL")
                                                            {
                                                                let _ = api
                                                                    .execute(&Command::Delay {
                                                                        group: name.clone(),
                                                                        url: test_url.clone(),
                                                                        timeout: 5000,
                                                                    })
                                                                    .await;
                                                            }
                                                        }
                                                    }
                                                }
                                                let _ = tx.send(CoreEvent::BackgroundNotice(
                                                    "自动测速已完成".into(),
                                                ));
                                            }));
                                        }
                                    }
                                    if ticks.is_multiple_of(10) {
                                        let _ = crate::extras::rotate_log(context);
                                    }
                                }
                                if snapshot_task.as_ref().is_none_or(|t| t.is_finished()) {
                                    let full_poll = ticks.is_multiple_of(poll_every);
                                    let api = client.clone();
                                    let tx = events_tx.clone();
                                    let gen_ref = snapshot_gen.clone();
                                    let started_gen = gen_ref.load(Ordering::Acquire);
                                    snapshot_task = Some(tokio::spawn(async move {
                                        if !full_poll {
                                            if let Err(error) = api.get(&["version"]).await {
                                                let _ = tx.send(CoreEvent::Offline(
                                                    error.to_string(),
                                                ));
                                            }
                                        } else {
                                            match api.snapshot().await {
                                                Ok(snapshot) => {
                                                    if gen_ref.load(Ordering::Acquire)
                                                        == started_gen
                                                    {
                                                        let _ = tx.send(CoreEvent::Snapshot(
                                                            Box::new(snapshot),
                                                        ));
                                                    }
                                                }
                                                Err(e) => {
                                                    let _ = tx.send(CoreEvent::Offline(
                                                        e.to_string(),
                                                    ));
                                                }
                                            }
                                        }
                                    }));
                                }
                            }
                        }
                    }

                    if let Some(task) = active_cmd {
                        task.abort();
                    }
                    if let Some(task) = snapshot_task {
                        task.abort();
                    }
                    if let Some(task) = status_task {
                        task.abort();
                    }
                    for task in import_tasks {
                        task.abort();
                    }
                    if let Some(task) = auto_delay {
                        task.abort();
                    }
                    if let Some(task) = auto_update {
                        task.abort();
                    }
                    log_task.abort();
                    let _ = log_task.await;
                })
            })
            .context("无法启动内核连接线程")?;
        Ok(Self {
            commands,
            events,
            logs,
            stop,
            thread: Some(thread),
        })
    }
    pub fn send(&self, command: Command) -> Result<()> {
        self.commands
            .try_send(command)
            .map_err(|_| anyhow!("请求队列已满或连接线程已退出"))
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.stop.send(true);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
