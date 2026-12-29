# v0.1.0 验证记录

环境：Linux，Rust 1.93.1，终端模拟模式。日期：2026-09-06。

## 自动检查

- `cargo fmt --check`：通过。
- `cargo clippy --locked --all-targets -- -D warnings`：通过。
- `cargo test --locked`：17 项集成测试通过。
- `cargo build --locked --release`：通过。
- `clash-verge-tui --version`：`0.1.0`。

测试范围：八个页面及所有分组、深浅主题、76×24 / 100×30 / 120×40 / 180×52 四种尺寸；全部设置表单滚动与默认值保存；中文编辑；筛选后条目定位；订阅与规则增删改；增强链排序；连接关闭确认；日志暂停；分类检测；备份历史与恢复；独立持久化；损坏文件保留；命令行参数与确定性快照。

## 真实终端检查

在独立临时状态目录运行发布二进制，通过系统 PTY 输入并检查保存结果：

- 八个主页面切换。
- Bracketed paste 输入订阅名称和 URL，提交保存。
- 取消关闭全部连接后保留原会话。
- 解锁检测演示流程和本地备份。
- 弹窗打开期间 120×40 → 76×24 → 120×40 缩放。
- 正常退出、离开备用屏幕、恢复原始 termios 设置。

## 视觉与文档检查

- 八个页面使用实际 Ratatui 缓冲区生成 SVG；PNG 由对应内容渲染用于预览。
- 已检查中文双宽字符、表格选中状态、主页图表及八页预览总览。
- README 中英文命令一致，文档相对链接有效。
- GitHub Actions 已配置；本记录为本地检查结果，尚未运行远端 CI。

未验证：真实 mihomo 连接、系统代理、TUN、订阅下载、WebDAV 网络同步与其他操作系统。

## v0.1.1 补丁验证 · 2026-09-06

- 20 项集成测试通过；Clippy、发布构建与格式检查通过。
- 新增同一终端反复缩放回归：120×40 → 180×52 → 76×24 → 220×70 → 120×40，检查图表每一列均有绘制、坐标右对齐、历史不因缩放推进。
- 新增勾选框渲染、当前订阅完整显示与开关切换回归。
- 新增 Vim 开关与 `j/k` 提示、按键行为一致性回归。
- 更新八页预览，另检查 180×52 首页放大效果。

## v0.1.2 交互验证 · 2026-09-06

- 31 项自动化测试通过（5 项单元测试、26 项集成测试）；Clippy、格式检查和发布构建通过。
- 双击与 Enter 在全部主页面、页内分组和备份恢复上的行为一致；单击不执行行操作。
- 检查双击时限、点击位置、释放事件、第三次点击、筛选排序、鼠标关闭，以及输入、滚动、拖动、缩放后的计次重置。
- 首页左右焦点与 Tab 切换保留左侧选中项，小窗口保留订阅管理按钮；Vim h/l 不影响表单文本输入。
- 全部页内标签支持左右切换和边界循环，日志等级过滤结果符合当前标签。
- 发布二进制在真实 PTY 中通过 SGR 鼠标双击打开系统代理表单并保存，首页 Right + Enter 跳转后创建订阅，左右切换日志等级，退出后恢复终端设置。
- 更新八页预览并检查首页焦点样式。

## v0.1.3 入口点击验证 · 2026-09-06

- 32 项自动化测试、Clippy、格式检查与发布构建通过。
- 新增首页实际按钮命中区域的鼠标回归，覆盖 76×24 和 120×40：首次点击只高亮，切回左侧后需重新选中，清除双击计时后再次点击仍可进入，键盘已聚焦时点击可直接进入。

## v0.1.4 导航区域验证 · 2026-09-06

- 33 项自动化测试、Clippy、格式检查与发布构建通过。
- 在 24、30、32、34、40、52 行窗口检查 8 个导航入口，覆盖每项左右边缘及上下留白的点击，确认跳转正确、点击区域不重叠。
- 检查选中项整块背景与边框，并更新八页预览。

## v0.1.5 紧凑布局验证 · 2026-09-07

- 35 项自动化测试、Clippy、格式检查与发布构建通过。
- 验证 2–8 页全部分组在小窗口和标准窗口下连续单行显示，滚动后仍保留选中项。
- 使用 40 条独立日志核对可见文字、鼠标命中位置与滚动偏移，避免行距调整造成错选。
- 验证备份历史和页面跳转列表连续排列、表单字段之间无多余空行，同时保留左侧导航的大点击区域。
- 更新八页预览。

## v0.2.0 mihomo 连接验证 · 2026-09-07

环境：Linux，Rust 1.93.1，本机 `verge-mihomo` v1.19.29。46 项自动化测试、Clippy、格式检查和发布构建通过。所有实际网络测试在独立目录和 127.0.0.1:17897 / 19097 上执行。

- 自动化回归覆盖原有交互，以及认证头、特殊名称 URL 编码、401 / 403 错误脱敏、订阅下载代理、部分导入失败保留、独立配置约束、日志流、断连恢复、后台线程停止、真实组成员、规则索引、连接 UUID 和 UI 偏好分离。
- 订阅 1：下载 35 个节点、3 个订阅策略组、914 条规则；内核 API 返回 45 个代理条目和 4 个策略组（含内置项）。
- 订阅 2：直接请求和原有访问线路返回 Cloudflare 403；通过订阅 1 的代理线路，使用本程序 `--subscription-proxy` 成功下载 72 个节点、9 个订阅策略组、9,263 条规则。
- 从真实 TUI 重读订阅列表并切换到订阅 2，内核 API 返回 88 个代理条目、9,263 条规则；当前订阅索引正确保存。
- 订阅 1 的抽样测速得到 324 ms、761 ms；两个节点通过显式本地代理的 curl HTTPS 请求均返回 204。
- 订阅 2 的实际节点抽样：3 个 VLESS 节点分别为 175 ms、155 ms、257 ms，1 个 Hysteria2 节点超时；成功节点的 curl HTTPS 请求返回 204。未对全部节点可用性作保证。
- 在真实 PTY 中验证 LIVE 页面、节点选择、模式切换、规则启停、活动连接出现与关闭、大规则列表响应、窗口缩放、退出及终端恢复。
- 订阅 URL、节点信息、密钥、配置和原始日志只保存在 Git 忽略的本地私有目录；本记录不包含这些凭据。
- 尚未验证系统代理、TUN 管理和其他未接入功能；原有 Clash Verge 实例未被接管。

## v1.0.0 Linux 功能验收 · 2026-09-07

58 项自动化测试、格式检查、Clippy 与发布构建通过。

- 真实工作区：空配置启动、界面订阅导入、YAML/JavaScript 生效、禁用脚本、非法配置回滚、定时更新、重启恢复。
- 配置校验使用独立目录与资源副本；网页目录在校验沙箱内映射，避免与运行缓存和路径限制冲突。
- GNOME 系统代理在私有 keyfile 数据库测试设置、守卫和恢复；GIO 原生代理解析器验证 PAC 为普通网站返回代理、为绕过域名返回直连。
- 独立网络命名空间实测 TUN 启用/禁用及清理、DNS 应答、LAN 地址监听、端口切换、TCP 隧道，以及关闭外部 HTTP 后通过私有 socket 重启连接。
- systemd 用户服务实测安装、启动、附加诊断、退出界面保持运行、杀死测试内核后自动恢复、停止与卸载。测试单元已卸载。
- 加密备份与 WebDAV 控制服务器测试覆盖上传、远端列表、错误密码不修改状态、恢复、删除和路径校验。
- GeoData 更新返回 204，WebUI 下载返回 200 并生成 160 个文件；工作区内核从 v1.19.29 更新为 v1.19.30，系统 `/usr/bin/verge-mihomo` 仍为 v1.19.29。
- 通过已测速的真实节点测试 8 个网页服务：Netflix、YouTube Premium、Disney+、Spotify、Gemini 页面可达；ChatGPT、Claude、TikTok 返回验证页面，正确标记为未知而非已解锁；出口地区为 US。
- 已验证两个私有订阅的加载与抽样出站；测试 URL、节点凭据、原始配置、密钥与终端原始输出仅在 `.local/`，不纳入发布。
- 系统集成验收限定 Linux/GNOME；TUN 权限以隔离命名空间验证，不对主机真实路由做切换。网页检测不代表账号或付费播放授权。

## v1.1.0 自管内核与发行验收 · 2026-09-07

- 61 项自动化测试通过；格式、Clippy、发布构建和 CLI 帮助检查通过。公开帮助中不再出现 `--connect` 或用户内核参数。
- 使用官方 `mihomo-linux-amd64-v1.19.29.gz` 验证压缩包 SHA-256、解压后二进制 SHA-256 和 `mihomo -v`；两个哈希均写入应用，arm64 对应哈希写入同一发行定义。
- 在临时 HOME 构建 Linux x86_64 组合包，通过同一 `scripts/install.sh` 从本地发行资产安装；已安装程序自动发现 `~/.local/lib/clash-verge-tui/core/v1.19.29/mihomo` 并完成 `--check`。
- 使用没有预置内核的源码构建验证首次启动官方下载；缓存和工作区副本权限均为 `0700`，权威清单、版本关系和控制密钥均为 `0600`。
- 用 `/bin/true` 覆盖工作区内核后再次启动，程序按固定二进制哈希恢复官方 v1.19.29；`--check` 退出后代理和控制端口均已释放。
- systemd 单元只保存应用和数据目录，不保存外部内核路径；无参数前台启动和 daemon 使用同一工作区解析规则。
- GitHub Release 工作流包含原生 Linux x86_64 与 aarch64 runner，远端双架构构建、资产发布及公开一键安装在推送 v1.1.0 标签后记录。

## v1.2.0 订阅链接导入验证 · 2026-09-07

- 66 项自动化测试覆盖既有功能和本次新增流程；格式、Clippy、测试及 release 构建均按发布门槛执行。
- 自动化回归覆盖链接字段与按钮渲染、点击动作、Enter 导入、无效 URL、异步工作线程、表单保留和 YAML 内容回填。
- 模拟服务器验证下载返回完整原文，并在写入表单前完成 Clash YAML 校验；下载动作不创建订阅文件。
- 用户提供的 HTTPS 链接返回 200，通过真实导入代码得到 35 个节点、3 个策略组；私有配置以 `0600` 写入临时目录，仅用于核对下载层。
- 在 `120 × 40` 真实 PTY 中使用鼠标点击“导入”和“Ctrl+S 保存”，完整经历下载、独立内核校验、GeoSite/MMDB 首次准备、运行配置应用和事务提交；退出后测试端口已释放。
- 重新构建 v1.2.0 x86_64 应用/内核组合包，在临时 HOME 通过发行版 `install.sh` 安装，并由已安装程序完成 Mihomo v1.19.29 `--check`。
- 测试链接、响应头、原始 YAML 和节点信息均未写入源码、测试夹具、文档或 Git 历史。

## v1.3.0 首页端口与 TUN 权限服务验证 · 2026-09-07

- 72 项自动化测试覆盖首页端口行、最小窗口滚动、`s` 保存应用、无效端口、TUN 服务确认、TUI 密码表单、密码 Debug 去敏、服务单元和 CLI 状态。
- 在隔离网络命名空间以新工作区无参数启动，`--check` 返回 `mixed_port: 7890` 与 Mihomo v1.19.29；未占用或修改主机现有 7890 监听器。
- 当前主机 `/dev/net/tun`、sudo、systemd、getcap/setcap 均存在；失败工作区的官方内核没有 `CAP_NET_ADMIN`，确认旧提示来自缺少能力和 1 秒网卡等待时间。
- 将网卡创建/移除等待提高到 5 秒并补充明确状态；在用户/网络隔离命名空间完整通过 TUN 创建/关闭、DNS、LAN 绑定、端口切换、TCP 隧道和私有控制器重启。
- 生成并检查按 UID/工作区散列命名的 systemd `.path`/`.service`：root 助手限制为 `CAP_SETFCAP`，验证官方内核哈希、文件类型、所有者和写权限，只授予网络管理/绑定能力。
- 在隔离用户命名空间以临时官方内核执行隐藏 root 助手，成功得到 `cap_net_bind_service,cap_net_admin=ep`；未修改用户正在运行的工作区内核。
- 图形 PolicyKit 路径已移除；TUI 密码字段使用 Secret 遮罩，命令 Debug 去敏，密码从字段取出后只通过管道发送给 `sudo -S`，相关字节和命令对象在使用后清零。
- 未在自动测试中使用或记录真实系统密码；最终 sudo 授权由用户在已发布 TUI 的密码框内完成。
- 重新构建 v1.3.0 x86_64 组合包并在临时 HOME 安装；已安装程序通过 Mihomo v1.19.29 `--check`，同时包含首页端口与终端内 TUN 密码快照。

## v1.3.1 订阅导入入口可见性 · 2026-09-07

- 73 项自动化测试覆盖既有流程，以及真实/演示新增表单的字段顺序、默认焦点、导入按钮命中区和工具栏入口。
- 在 120×40 与最低 76×24 快照中，第一行均完整显示“订阅文件链接”和 `[ 导入 ]`，下方紧接“订阅配置 YAML”。
- 真实远程订阅编辑表单读取已保存的完整 YAML；名称、代理、更新间隔和本地文件字段移到配置区之后。
- 更新 `profile-import.svg` 并使用浏览器渲染检查中文、按钮边界、输入焦点、YAML 编辑区和底部操作提示。
- GitHub TLS 握手出现一次瞬时失败后，补充全错误重试并成功生成、安装 v1.3.1 x86_64 组合包；安装后二进制的 76×24 快照保持相同布局。

## v1.3.2 订阅导入点击与自动命名 · 2026-09-07

- 75 项自动化测试通过；新增测试在 120×40 和最低 76×24 窗口向 `[ 导入 ]` 命中区发送真实鼠标按下事件，不再只检查动作是否存在。
- 验证订阅下载可在前一个 mihomo 操作完成前排队；其完成事件不会清除下载请求，随后仍会将 YAML 与名称写回原表单。
- 验证空名称按订阅标题、附件文件名、配置名称、来源域名和 IP 通用名称的顺序补全，同时保留用户已输入名称。
- `cargo fmt --check`、Clippy 严格警告、完整测试和 release 构建通过；重新生成 v1.3.2 订阅导入 SVG 快照。
- 生成 v1.3.2 x86_64 应用/内核组合包，在隔离目录通过 `install.sh` 安装；已安装程序以独立端口完成 Mihomo v1.19.29 `--check`，退出后端口释放且无残留进程。

## v1.3.3 TUN 权限服务安装修复 · 2026-09-07

- 检查本机失败残留确认 sudo 已完成：root helper 与 systemd 单元已经写入；`.path` 为 `bad-setting`，日志显示带引号的 `PathChanged` 被视为非绝对路径。
- 服务日志同时显示 helper 读取私有 `0700` 内核时返回 `Permission denied`；能力边界补充 `CAP_DAC_READ_SEARCH` 与 `CAP_FOWNER`，仍只用 `CAP_SETFCAP` 修改文件能力。
- 新增 systemd 路径转义、生成单元验证、sudo 密码/策略/helper 错误分类回归；生成的含空格工作区单元通过本机 `systemd-analyze verify`。
- 77 项自动化测试以及格式、Clippy 严格警告和 release 构建通过；重新生成 v1.3.3 TUN 密码弹窗 SVG 快照。
- 生成 v1.3.3 x86_64 应用/内核组合包，在隔离目录通过 `install.sh` 安装，并以独立端口完成 Mihomo v1.19.29 `--check`。
- 验证未读取、使用或记录真实系统密码；发布安装后由用户在 TUI 密码框重新执行一次修复后的授权流程。

## v1.3.4 TUN 关闭与受控重启 · 2026-09-07

- 本机失败现场显示 `cvtun0` 在关闭热重载后仍为 `UP`；core.log 随后记录回滚开启失败 `device or resource busy`，确认 Mihomo v1.19.29 不会在该热重载路径销毁旧设备。
- 工作区测试验证 TUN 子树变化只暂存已校验配置，不调用 `/configs` 热重载；完整旧快照可恢复为权威清单。
- 工作线程测试验证 TUN 变化发送专用重启事件，界面仅在对应工作区操作成功后请求主进程重启。
- 80 项自动化测试以及格式、Clippy 严格警告和 release 构建通过；重新生成 v1.3.4 TUN 密码弹窗 SVG 快照。
- 在独立 tmux/PTY 工作区以真实 Mihomo v1.19.29 修改关闭状态下的 TUN 设备名；保存后核心 PID 被替换、设置保持关闭并正确提交，退出后测试端口释放且无残留进程。
- 生成 v1.3.4 x86_64 应用/内核组合包，在隔离目录通过 `install.sh` 安装，并以独立端口完成 `--check`；未停止或修改用户当前运行中的 TUN 连接。

## v1.4.0 界面语言与录制准备 · 2026-09-07

- 本地验证通过：86 项自动化测试、`cargo fmt --check`、Clippy 严格警告与 release 构建
- 覆盖三种语言的 8 页、分组和设置表单，在 `76 × 24` 与 `120 × 40` 下检查导航与字段点击区域；保留原有图表缩放、双击、订阅导入和 TUN 回归
- 验证 Linux locale、`Hans` / `Hant`、环境变量优先级、英文兜底与 `--language` 覆盖；保存语言在演示与真实工作区中均可重新读取，离线或内核操作进行中仍可修改界面偏好
- 真实 tmux PTY 验证：英文启动 → 打开语言表单 → 切换繁体并 `Ctrl+S` 保存 → 退出 → 重新启动后继续使用繁体；测试使用独立演示目录
- 订阅名称、节点名称、配置和真实内核日志保留原文；定向测试检查包含中文界面关键词的用户名称不被替换，英文导入按钮在最小窗口仍可点击
- 生成英文、繁体首页与中英导入 / TUN 表单 SVG；快照来自实际 Ratatui 缓冲区，不读取用户工作区
- 生成 x86_64 应用 / mihomo v1.19.29 组合包；隔离安装通过 `--check`、私有配置权限与内核退出后的端口释放检查；随后安装同一组合包供本机录制
- README 双语命令、居中标题、相对链接与依赖许可清单检查通过；删除中文 CHANGELOG，保留英文版本记录
- 本版本尚未提交、打标签、推送或运行远端 CI；等待用户提供 MP4 后再处理发布，aarch64 发行物尚未构建

### 同版本本地修复：TUN DNS、订阅保存与嵌套错误

- 89 项自动化测试、Clippy 严格警告、格式与 release 构建通过，版本号保持 `1.4.0`，没有提交或推送
- 对照固定 mihomo 所用 sing-tun `v0.4.21`：TUN 启停分别执行 `resolvectl domain/default-route/dns/revert`；systemd 对这些操作检查发送方 `CAP_NET_ADMIN`，原内核文件能力不能传递给执行后的 resolvectl
- 增加用户/工作区隔离的系统 resolvectl 副本与权限维护；系统原始可执行文件不改动。副本归请求 UID 所有、0700、CAP_NET_ADMIN；更新路径服务同时监视系统 resolvectl，权限校验涵盖副本内容、所有者、权限和能力
- 真实内核与独立 PTY 验证：已保存 TUN、权限未安装时，启动临时关闭 TUN 并显示终端内升级密码框，权威配置的开启意图仍保留；未创建测试网卡
- 验证订阅表单文本中可以输入 s，Tab / Shift+Tab 聚焦保存按钮后按 s 保存；Ctrl+S 兼容保留
- 验证英文嵌套错误 `操作失败：端口 7890 已被占用` 完整显示为 `Operation failed: Port 7890 is already in use`
- 本机无可用的免交互 sudo 授权；未安装新的 root 权限辅助程序，未宣称实际 DNS 授权调用已通过。需要用户在新 TUI 中完成一次服务升级，再实测 TUN 开启和关闭

### 同版本续接：受限 DNS 服务与 TUN 共存保护

- 上一任务的受限 root DNS 服务已实现并安装；其本地记录显示四种 DNS 操作及独立配置的 3 次 TUN 启停成功。该结果不等同于桌面代理共存验证
- 续接时通过桌面内核 API 临时关闭 / 恢复 TUN，网卡未释放，实际工作区测试未执行；用户报告桌面代理受到影响，并自行重装桌面 TUN 服务恢复。停止此类测试，后续不操作桌面服务、内核或网卡
- 新增 TUN 设置预检及内核启动前检查：其他活动 TUN 网卡存在时拒绝自动路由，已有网卡同名时拒绝启动；关闭操作和本工作区已运行网卡不被误拦截。该检查采取保守策略，不保证多个 TUN 的并发兼容性
- 使用临时 sysfs 结构验证外部活动 TUN、本工作区网卡、关闭状态、禁用自动路由、同名网卡、已关闭网卡与 TAP 分支；不创建网卡或修改主机路由
- 本地 92 项测试通过，格式检查、Clippy 严格警告与 release 构建通过；DNS 服务参数及 systemd 单元验证保留。实际工作区的 TUN / DNS 共存验收未完成，不宣称已经通过
- 同步中英文 README、英文 CHANGELOG 与项目约定，移除已失效的 resolvectl 文件能力副本方案说明；保留 `1.4.0`，未提交、打标签、推送或运行远端 CI
- 在临时 HOME 中重新构建 x86_64 组合包并通过 install.sh 安装；已安装二进制以独立工作区和空闲端口两次完成 `--check`，确认 Mihomo v1.19.29、0600 配置权限、退出后端口释放及损坏内核自动修复。随后通过相同安装脚本更新本地 TUI 二进制，未重启或修改桌面 Clash Verge 服务

### 同版本本地修复：静默启动与 TUN 服务管理入口

- 删除启动时的“准备 mihomo 工作区”提示，保留真实启动错误输出
- “设置 → 系统”增加安装 / 修复与卸载入口，使用确认弹窗和 Secret 密码表单；手动安装不自动开启 TUN 或重启内核。卸载前在界面、后台调用及 root 助手检查当前工作区已关闭 TUN，保留订阅和配置
- 卸载先停止当前工作区的权限监视器和 DNS 服务，再移除对应单元与内核能力；操作错误向用户报告，不操作桌面 Clash Verge
- 95 项本地测试、格式检查、Clippy 严格警告及 release 构建通过；新增回归覆盖标准 / 最小窗口的入口命中区、确认取消、密码遮罩和 Debug 去敏、安装不自动开启 TUN、卸载状态及启用中拒绝卸载
- 生成中英文设置页面 SVG 和最小窗口英文快照；临时 HOME 组合包安装通过启动检查、固定内核哈希、0600 权限、端口释放和损坏内核修复，并确认启动提示消失
- 已更新本地 1.4.0 TUI 二进制；本轮未实际安装或卸载主机 root 服务，未提交、打标签、推送或运行远端 CI

### Gitee 安装来源 · 2026-09-08

- 安装脚本增加 `--source github|gitee`，默认 GitHub；Gitee 使用发行版 API 查询稳定版本，并从同仓库下载组合包与 SHA-256 文件。显式来源优先于仓库环境变量，保留指定版本、自定义仓库、资产目录和安装目录
- 8 项网络隔离安装测试通过：默认 GitHub、Gitee 双架构、指定版本跳过 API、自定义仓库及尾部 .git、资产与安装目录覆盖、空发行版、无效标签与参数、附件缺失和归档校验失败。失败场景保持原安装；测试使用合成可执行文件，不冒充真实架构运行验证
- shell 语法、差异格式与中英文 README 命令一致性检查通过；安装测试加入 CI 配置，但未运行远端 CI
- 临时 HOME 重新生成真实 x86_64 组合包，以本地资产覆盖运行 `--source gitee` 安装；已安装程序通过 `--check`、Mihomo v1.19.29 二进制哈希、0600 配置权限、退出端口释放和损坏内核自动修复
- 只读检查发现 Gitee 仓库源码可访问，但发行版 API 返回空列表；尚未完成真实 Gitee 附件下载安装。公开命令生效前需同步新版脚本并上传同标签的双架构组合包、校验文件与 install.sh
- 版本保持 1.4.0；未提交、打标签、推送或发布 Gitee 发行版，未操作桌面代理或主机 TUN 服务

### 首页语言与统一保存 · 2026-09-08

- 首页快捷控制新增“界面语言”，Enter / 双击打开单字段选项，左右选择并按 s 保存；真实模式离线或其他后台请求进行中仍可保存界面偏好，不发送内核请求
- 规则、设置、订阅和其他普通编辑表单统一显示 s 保存。所有表单支持 Tab / Shift+Tab 聚焦保存按钮后按 s / Enter，鼠标直接保存；选项、开关、数字字段可直接按 s，文本和密码字段保留字母 s 输入，Ctrl+S 兼容保留
- 97 项本地测试、格式、Clippy 严格警告和 release 构建通过；新增标准 / 最小窗口回归覆盖语言行可见性及命中区、离线保存与重新读取、规则和设置文本输入与保存按钮
- 独立 76×24 tmux PTY 验证首页语言选择、普通 s 保存、语言持久化及退出；重新生成中英繁首页和中英表单预览，未读取用户状态
- 重新打包并在临时 HOME 安装，独立工作区 --check 与退出端口释放通过；随后更新本地 TUI 二进制。版本保持 1.4.0，未提交或推送，未操作桌面 Clash Verge 或主机 TUN 服务

### README 演示 GIF · 2026-09-08

- 从用户录制的 2560×1440 MKV 提取英文 6.2–23.5 秒和中文 26.4–40.0 秒；裁剪桌面栏、终端标题 / 标签与滚动条，遮盖底部订阅地址区域
- 输出 1440×762、10 fps、循环 GIF：英文 173 帧 / 17.3 秒 / 5343909 字节；中文 136 帧 / 13.6 秒 / 4257284 字节。解码检查通过，并检查首帧、语言切换边界及地址遮盖
- 本地双语 README 标题下加入对应 GIF，注明本地 v1.4.0 预览；独立 codex/readme-demo 分支的 c36c570 仅包含双语 README 插入和两份 GIF，保留主工作区所有未发布功能修改
- HTTPS 推送被 GitHub 拒绝，提示现有用户名或令牌无效；内置浏览器未登录，尚未上传完成。等待恢复有效认证后推送该演示文档提交，不宣称远端已更新

### v1.4.0 发布准备 · 2026-09-08

- 用户已授权发布本版本；删除 19 张过时或未引用的预览，仅保留 README 引用的 7 个 GIF / SVG，双语文档本地链接检查通过
- 重新完成格式、Clippy 严格警告、97 项 Rust 测试、release 构建、shell 语法与 8 项安装脚本回归；本地组合包、临时 HOME 安装、固定内核校验和修复已在上述记录验证
- Git 推送认证恢复；本次将完整 v1.4.0 改动推送 master，并在远端 CI 通过后建立正式注释标签。远端发布与资产验收结果另行记录
- 首次远端 CI（34143968293）在 Rust 1.98 Clippy 的 cloned_ref_to_slice_refs 检查失败；搜索页面的单元素参数切片改为借用，保持显示行为不变，随后重新执行本地检查与远端 CI

### v1.4.0 正式发布验收 · 2026-09-08

- [master CI 34144228211](https://github.com/wty-yy/clash-verge-tui/actions/runs/34144228211) 通过；注释标签 v1.4.0 指向 cbc6f3c，未移动既有发布标签
- [Release 34144520111](https://github.com/wty-yy/clash-verge-tui/actions/runs/34144520111) 的 x86_64、aarch64 与发布任务全部成功；[v1.4.0 发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.4.0) 包含两个组合包、两个 SHA-256 文件与 install.sh
- 从公开发行地址下载全部 5 个资产；两个架构的归档 SHA-256、Mihomo 二进制哈希、架构 / 版本清单和 MIT / GPL 许可检查通过；发行版 install.sh 与仓库脚本完全一致
- 使用下载的正式 install.sh，在临时 HOME 按默认 GitHub latest 路径完成公开一键安装。已安装 x86_64 程序通过 --check、Mihomo v1.19.29、0600 配置权限、退出后端口释放和损坏内核自动修复；aarch64 完成原生远端构建与本地归档检查，未在本机执行
- 两份 GIF 与清理后的 README 已推送；本次只发布 GitHub，Gitee Release 附件仍需单独同步

### v1.4.1 musl 兼容修复 · 2026-09-08

- 服务器 4090_133_proxy 实测为 Ubuntu 20.04.4、x86_64、glibc 2.31、curl 7.68.0；v1.4.0 GNU 二进制依赖 GLIBC_2.39，旧 curl 不支持 --retry-all-errors
- 本地 Rust 1.93.1：格式、Clippy 严格警告、97 项 Rust 测试、release 构建与 10 项安装脚本回归通过；新旧 curl 参数选择均覆盖
- x86_64 musl 静态构建与打包通过；readelf 检查无 INTERP、NEEDED 或 GLIBC 符号，旧 GNU 二进制被正确拒绝；发行包保留固定 Mihomo、MIT/GPL 并加入 musl 原文许可
- 本地及 Ubuntu 20.04 容器的临时 HOME 安装通过；服务器独立临时 HOME 使用原有 curl 7.68 安装本地传输的归档，通过 --check、0600 配置权限、退出后内核清理与端口释放、损坏内核修复、76×24 / 120×40 快照
- 未操作服务器已有代理、TUN、服务或正式安装目录；上述安装使用 file:// 资产来源，公开 GitHub latest 安装与 aarch64 原生运行将在正式发布流程另行记录

### v1.4.1 正式发布验收 · 2026-09-08

- [master CI 34145526729](https://github.com/wty-yy/clash-verge-tui/actions/runs/34145526729) 与[手动双架构预检 34145556985](https://github.com/wty-yy/clash-verge-tui/actions/runs/34145556985) 全部通过；aarch64 在原生 ARM runner 构建并在 ARM Ubuntu 20.04 容器执行安装、--check、权限、清理与修复检查
- 注释标签 v1.4.1 指向 a3b529c；[标签 CI 34145734636](https://github.com/wty-yy/clash-verge-tui/actions/runs/34145734636) 与[Release 34145734620](https://github.com/wty-yy/clash-verge-tui/actions/runs/34145734620) 全部通过，未移动 v1.4.0
- [v1.4.1 发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.4.1) 的两个归档、两个 SHA-256 文件与 install.sh 均已公开下载；归档校验、两个架构的静态链接、Mihomo 固定哈希、musl target 清单及三份许可通过，公开安装脚本与源码一致
- 本地使用正式归档完成完整安装回归；4090_133_proxy 在临时 HOME 使用公开 GitHub latest 安装脚本与归档完成安装、--check 和真实演示 PTY 启动/退出，终端属性恢复通过；移除临时安装的内核后，程序通过 HTTPS 重新下载并验证固定内核
- 非交互 SSH 会话未设置代理，直连 GitHub 超时；公开下载验收使用仅在测试 SSH 会话内监听回环地址的临时 SOCKS 转发，不修改服务器代理配置或现有服务。TUN 未开启，服务器正式安装目录未改动
- 补充本地 DNS 解析检查在启动阶段遇到控制器端口 19097 已占用，未进入 DNS 验证；未结束占用端口的进程。用户确认新版可用并要求停止验证，因此停止后续测试

### v1.4.2 GeoSite 随包修复 · 2026-09-08

- 固定 `MetaCubeX/meta-rules-dat` 提交 `464ce81256c01af2ea0d464e0481fe4726519dcf` 的 `GeoSite.dat`，SHA-256 为 `c5fe9448d979391192f5bd553b5e28c39efdc9bd857b7c879a7d995fded0c3fe`；发行包同时附带 GPL-3.0 许可文本
- `prepare_binary` 在首次配置校验前将发行包 GeoSite 数据原子写入工作区，校验文件类型和哈希，保留已有工作区数据；安装脚本缺少 GeoSite 或许可时保持原安装不变
- x86_64 musl 发行包构建、归档校验、临时 HOME 安装、Mihomo `GEOSITE` 离线校验、GeoSite 数据修复和 76×24 / 120×40 快照通过；Clippy、完整 Rust 测试套件和 11 项安装脚本回归通过

### v1.5.0 发布验证 · 2026-09-16

- 本地检查通过：`sh -n scripts/install.sh`、13 项安装脚本回归、13 项 `deploy/gh-mirror` Worker 测试、`cargo fmt --check`、Clippy、完整 Rust 测试套件、`cargo build --locked --release`；`--version` 为 `1.5.0`
- `clash-verge-tui.wty-yy.top` 镜像实测：`/health` 返回 `ok`；镜像下载的校验文件与 23 MB 完整包 SHA-256 与发布值一致，响应头含 `x-mirror` 与 `x-mirror-cache`
- 临时 HOME 中运行发行版 `install.sh --source proxy`，经镜像安装 `v1.5.0` 与 mihomo `v1.19.29`；`--check` 返回 `app_version 1.5.0`、`expected_core v1.19.29`、`managed true`
- 远端 CI 与标签 CI 通过；Release 工作流双架构 musl 构建、Ubuntu 20.04 容器安装验证与 publish 通过（x86_64 首次运行出现一次瞬时控制器响应失败，重跑通过）
- 镜像域名改为 `clash-verge-tui.wty-yy.top` 后重新生成并替换 Release 的 `install.sh` 资产（标签与二进制未变）；`/install.sh | sh -s -- --source proxy` 经新域名安装与 `--check` 复验通过，GitHub 与镜像提供的脚本内容一致

### v1.5.0 首次订阅卡顿修复 · 2026-09-17

- 定位：`external-ui-url` 被无条件写成 GitHub metacubexd zip，且未设置 `geox-url`，mihomo 在解析配置的同步路径里以直连方式下载网页界面与 `geoip.metadb`（日志 `Match using DIRECT`，单文件 90 秒超时）；`mihomo -t` 校验目录同样缺数据、随后又被删除，运行内核重复下载。控制器在初始化/重启窗口不可用，界面显示 `控制器请求失败: error sending request`，首次添加订阅因此长时间卡住
- 发行包新增固定 `geoip.metadb`（`MetaCubeX/meta-rules-dat` 提交 `464ce812`，SHA-256 `4eda34a0…`）与 MetaCubeXD 网页界面（`gh-pages` 提交 `28a9589f`，归档 SHA-256 `335c0cd4…`，许可提交 `4aeaa2c5`）；`prepare_assets` 在校验前播种 `core/geoip.metadb` 与 `core/ui`，保留用户已更新或镜像更新的数据
- `compose` 默认写入镜像 `geox-url` 与 `external-ui-url`，订阅自带的 geox 字段不再透传；设置页 GeoData 来源默认“镜像”，可切换 `MetaCubeX` 或自定义 `geox-url` YAML；校验 payload 移除 `external-ui-url`，`mihomo -t` 不再访问网络
- 内核补装镜像优先、GitHub 回退；Worker 增加 `/geodata`、`/ui`、`/core`、`/latest-version` 白名单路由（`/ui` 与 `latest` 资产 5 分钟缓存，固定内核 1 年）；应用版本检查镜像优先、GitHub API 回退；配置重载在控制器重启窗口内退避重试，首次连接前显示内核初始化提示
- 本地检查通过：`sh -n scripts/install.sh`、14 项安装脚本回归、18 项 Worker 测试、`cargo fmt --check`、Clippy 严格警告、完整 Rust 测试套件、`cargo build --locked --release`；新增 compose 镜像默认 / MetaCubeX opt-out / 自定义 geox-url 优先级与数据、UI 播种用例
- 真实内核临时 HOME 验证：用固定 mihomo v1.19.29 组装 v1.5.0 x86_64 归档，经 `install.sh` 安装后 `--check` 通过；validation.log 无任何下载、`Initial configuration complete, total time: 0ms`，`core/geoip.metadb` 与 `core/ui/index.html` 播种且权限 0600，删除三者后自动补齐，快照与退出清理通过
- 独立工作区 `--check` 生成的 `core/config.yaml` 中 `geox-url` 四个地址与 `external-ui-url` 均指向 `clash-verge-tui.wty-yy.top`；镜像新路由部署后实测 `/latest-version`、`/geodata/geoip.metadb`、`/ui/metacubexd.tar.gz`、`/core/v1.19.29/…gz` 均返回 200
- 本机无 musl 工具链，未本地运行 `package-linux.sh`；musl 双架构打包与 Ubuntu 20.04 容器安装验证由 v1.6.0 Release 工作流完成

### v1.6.0 正式发布验收 · 2026-09-17

- 推送 master `84340ae` 与注释标签 `v1.6.0`；[CI master 35202986408](https://github.com/wty-yy/clash-verge-tui/actions/runs/35202986408)、[标签 CI 35202991354](https://github.com/wty-yy/clash-verge-tui/actions/runs/35202991354) 与 [Release 35202991307](https://github.com/wty-yy/clash-verge-tui/actions/runs/35202991307) 全部 success；Release 工作流完成双架构 musl 构建、Ubuntu 20.04 容器安装验证与 publish
- [v1.6.0 发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.6.0) 含两个组合包、两个 SHA-256 与 `install.sh`，归档校验通过，公开发行脚本与仓库 `scripts/install.sh` 逐字节一致
- 双架构归档检查：`release.json` 的 GeoSite 与 geoip.metadb 哈希、mihomo 二进制哈希与包内文件一致；UI 160 个文件、5 份许可齐全；TUI 与内核均无 INTERP（静态）
- 镜像新路由实测：`/latest-version` 返回 `v1.6.0`；`/v1.6.0/<asset>` 与 `.sha256`、`/install.sh`（`release_version="v1.6.0"`）、`/geodata/geoip.metadb`、`/ui/metacubexd.tar.gz`、`/core/v1.19.29/mihomo-linux-amd64-v1.19.29.gz` 全部可用
- 临时 HOME 经 `curl https://clash-verge-tui.wty-yy.top/install.sh | sh -s -- --source proxy` 安装 v1.6.0；`--version` 为 `clash-verge-tui 1.6.0`，`--check` 返回 `app_version 1.6.0` / `expected_core v1.19.29` / `managed true`
- 新工作区播种 `geoip.metadb`、`GeoSite.dat` 与 `ui`，配置与数据权限 0600，validation.log 无任何下载且 `Initial configuration complete, total time: 0ms`
- 删除随包内核与工作区内核后重新 `--check`，自动经镜像下载固定内核，归档与解压后二进制 SHA-256 校验通过；`--check` 退出后无残留内核进程
- 未操作本机桌面代理、系统代理或 TUN 服务；aarch64 未在本机运行（无 ARM 环境），仅做静态链接与归档结构检查

### v1.7.0 本地验证 · 2026-10-18

- `cargo fmt --check`、Clippy、130 项自动测试通过；另手动运行真实发行包更新器测试 1 项通过
- 安装脚本 14 项、镜像路由 18 项测试通过；更新覆盖下载源回退、进度事件、校验失败保留旧安装、安装回滚与不安全归档拒绝
- 首页更新/下载状态验证三语及 `120×40`、`76×24` 和更小窗口，确认鼠标点击与键盘操作；预览位于 `docs/previews/home-update.svg`、`home-download-en.svg`、`home-update-76x24.svg`；真实 PTY 验证退出后终端恢复
- x86_64 musl 组合包在临时 HOME 和 Ubuntu 20.04 Docker 容器通过真实安装、Mihomo `v1.19.32` 启动、离线 GeoData 校验、私有权限、损坏内核/数据修复及退出清理
- 两种架构内核压缩包与 GitHub Release 资产 SHA-256 一致，解压后二进制哈希同步应用和打包脚本，静态链接检查通过；本次未执行 aarch64 原生构建/运行，也未触发远端 CI 或发布
- 规则缓存验证同源不受订阅映射顺序影响、不同来源不复用；首次导入/选择订阅应用 `rule` 模式，代理页默认规则使用的组，普通轮询保留手动选择

### v1.7.0 正式发布验收 · 2026-10-18

- 发布代码 `cb95b28` 与注释标签 `v1.7.0`；[master CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/39114860198)、[标签 CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/39114860291)、[Release](https://github.com/wty-yy/clash-verge-tui/actions/runs/39114860299) 均为 success
- 双架构完成原生 musl 构建、静态链接检查、Ubuntu 20.04 容器安装与内核/数据修复验证；[发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.7.0) 包含两个组合包、两个 SHA-256 与 `install.sh`
- 公开组合包重新下载后 SHA-256 通过，清单为应用 `1.7.0` / Mihomo `1.19.32` 与对应架构，发行版安装脚本和仓库一致；x86_64 公开下载返回 HTTP 200
- 镜像 `/latest-version` 返回 `v1.7.0`，`/install.sh` 的 `release_version` 为 `v1.7.0`

### v1.7.1 本地验证 · 2026-10-29

- 新工作区与缺少 `auto_launch` 的旧工作区默认开启自启，显式关闭保持不变；真实 TUI 启动时安装并启用当前工作区的 systemd 用户服务，演示、快照、诊断与 daemon 不执行自动安装
- 启用自启先执行当前 UID 的 `loginctl --no-ask-password enable-linger`，使用户服务无需登录即可启动；权限失败提供英文 CLI / 本地化 TUI 补救命令，关闭工作区自启只禁用该服务，不撤销其他服务共用的 linger
- 隔离 HOME、PATH 和模拟 systemd 命令验证服务启用、重复安装、关闭、权限失败；未操作当前用户的实际服务、代理或 TUN，未执行真实重启验证
- `sh -n scripts/install.sh`、14 项安装脚本回归、18 项镜像 Worker 回归、`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked` 与 `cargo build --locked --release` 通过；另使用本次实际归档单独运行发行包更新器 ignored 测试，通过
- x86_64 musl 静态构建与 `scripts/package-linux.sh` 打包通过，TUI 与内核均通过静态链接检查；临时 HOME 中经实际安装脚本安装 `1.7.1`，Mihomo `v1.19.32` 诊断、离线 GeoData 校验、私有权限、退出清理与损坏内核/数据修复全部通过
- 三语表单及 `120×40` / `76×24` 回归通过；实际 Ratatui 缓冲区预览位于 `docs/previews/startup-zh-CN.svg` 与 `startup-76x24.svg`，已渲染检查
- 版本同步为 `1.7.1`（Cargo 清单、锁文件与安装脚本）；本记录仅为本地验证，远端 CI 与发布结果单独记录

### v1.7.1 正式发布验收 · 2026-10-29

- 发布代码 `3fa55a0` 与注释标签 `v1.7.1`；[master CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/40830133049)、[标签 CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/40830133029)、[Release](https://github.com/wty-yy/clash-verge-tui/actions/runs/40830133051) 全部 success
- 双架构完成原生 musl 构建、静态链接检查与 Ubuntu 20.04 安装验证；[发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.7.1) 包含 x86_64 / aarch64 组合包、对应两个 SHA-256 文件和 `install.sh`
- 两个公开组合包重新下载后 SHA-256、版本清单、内核与 GeoData 哈希、五份组件许可及静态链接检查通过；发行版安装脚本与仓库一致
- 公开 x86_64 组合包在临时 HOME 中再次通过实际安装、Mihomo `v1.19.32` 启动、配置权限、退出清理与损坏内核/数据修复；未操作当前用户实际代理或 TUN，未执行真实重启验证
- 镜像 `/latest-version` 返回 `v1.7.1`，`/install.sh` 的 `release_version` 为 `v1.7.1`

### v1.7.2 本地验证 · 2026-12-01

- 固定内核升级至 Mihomo `v1.19.34`，核对 GitHub Release `x86_64`/`aarch64` 归档与解压二进制双重 SHA-256 并同步 `src/core_manager.rs`、`scripts/package-linux.sh`、`scripts/install.sh`、测试与文档；`x86_64` 二进制通过 `scripts/check-static.sh` 静态链接检查
- 完整支持外层 `select` 下嵌套隐藏（`hidden: true`）`url-test` 自动优选策略组：隐藏子组不污染顶部标签栏、保留订阅 `all` 顺序、按当前活跃叶子节点解析出站链与有效延迟、底部详情展示全部候选节点实时延迟（支持三语及 `76×24` / `120×40`）、`r` 测速与后台自动测速先并发刷新嵌套自动组并容忍部分子组超时、`c` 支持对高亮的嵌套自动组解除固定
- `sh -n scripts/install.sh`、14 项安装脚本回归、18 项镜像 Worker 回归、`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（137 项通过）与 `cargo build --locked --release` 通过；另使用本次实际归档单独运行发行包更新器 ignored 测试通过
- x86_64 musl 静态构建与 `scripts/package-linux.sh` 打包通过，TUI 与内核均通过静态链接检查；临时 HOME 中经实际安装脚本安装 `1.7.2`，Mihomo `v1.19.34` 诊断、离线 GeoSite 校验、私有权限、退出清理、损坏内核/数据修复与快照全部通过；规范化后的嵌套自动优选订阅通过 Mihomo `v1.19.34 -t` 校验
- 版本同步为 `1.7.2`（Cargo 清单、锁文件与安装脚本）；本次未在本地执行 aarch64 原生构建/运行，远端 CI 与发布结果单独记录

### v1.7.2 正式发布验收 · 2026-12-01

- 发布代码 `e41f390` 与注释标签 `v1.7.2`；[master CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/46648119995)、[标签 CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/46648119987)、[Release](https://github.com/wty-yy/clash-verge-tui/actions/runs/46648120213) 全部 success
- 双架构完成原生 musl 构建、静态链接检查与 Ubuntu 20.04 容器安装验证；[发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.7.2) 包含 x86_64 / aarch64 组合包、对应两个 SHA-256 文件和 `install.sh`
- 两个公开组合包重新下载后 SHA-256 与版本清单校验通过（应用 `1.7.2` / Mihomo `1.19.34` 与对应架构），发行版安装脚本与仓库一致
- 公开 x86_64 组合包在临时 HOME 中通过实际安装、Mihomo `v1.19.34` 启动、离线 GeoSite 校验、配置权限、退出清理与损坏内核/数据修复；未操作当前用户实际代理或 TUN
- 镜像 `/latest-version` 返回 `v1.7.2`，`/install.sh` 的 `release_version` 为 `v1.7.2`

### v1.8.0 本地验证 · 2026-12-01

- 深浅主题与全 8 页视觉美化：扩展语义色板与浅色强调色对比度、移除左上角 `╲╱` 图标对齐侧栏标题、补齐宽字符对齐的快捷控制、粗体 1 行表头、延迟/日志/规则/解锁分级着色、按键帽工具栏、收紧弹窗高度与 `inner` 按钮夹紧、修复 `60×18` 窄屏首页布局
- 流畅度与并发优化：事件循环批量合并输入（64 条/帧）、忽略无意义鼠标移动与按键释放重绘、动画/空闲自适应轮询（`16ms`/`50ms` + `80ms` spinner）、多行 YAML O(1) 视口裁剪、非阻塞后台 Worker（独立订阅下载、FIFO 操作队列、定期快照与状态检测解耦）及代次防旧快照回弹机制
- Mihomo 切换与操作等待显示：结构化 `PendingOp` / `PendingView` 覆盖全部实时操作，在顶栏胶囊、等待横幅、策略组摘要、侧栏、底栏、目标行与订阅导入弹窗统一展示动画与耗时，并补齐 140+ 条简/繁/英三语翻译
- 功能完备性修复：`设置 → 关于` 新增「检查更新」实时状态行（支持 Enter 检查/下载安装/重启生效）、接通 `enhance` 全局增强开关、修复实时模式 `订阅 → 配置增强` 与 `日志` 工具栏、保留窄屏 `规则` 复选框列、修复表单报错遮挡与人类可读时间戳及键盘边界用例
- `sh -n scripts/install.sh`、14 项安装脚本测试、18 项镜像 Worker 测试、`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（151 项通过）、`cargo build --locked --release` 及 72 组 `--snapshot` 矩阵与真实 PTY 验证全部通过；另使用本次实际归档运行发行包更新器 ignored 测试通过
- x86_64 musl 静态构建与 `scripts/package-linux.sh` 打包通过，临时 HOME 经 `scripts/test-release.py` 安装 `1.8.0` 并完成 Mihomo `v1.19.34` 启动、离线 GeoSite 校验、私有权限、损坏修复与退出清理；本次未在本地执行 aarch64 原生构建/运行，远端 CI 与发布结果单独记录

### v1.8.0 正式发布验收 · 2026-12-01

- 发布代码 `cdd881d` 与注释标签 `v1.8.0`；[master CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/46682110344)、[标签 CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/46682110761)、[Release](https://github.com/wty-yy/clash-verge-tui/actions/runs/46682110945) 全部 success
- 双架构完成原生 musl 构建、静态链接检查与 Ubuntu 20.04 容器安装验证；[发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.8.0) 包含 x86_64 / aarch64 组合包、对应两个 SHA-256 文件和 `install.sh`
- 两个公开组合包重新下载后 SHA-256 与版本清单校验通过（应用 `1.8.0` / Mihomo `1.19.34` 与对应架构），发行版安装脚本与仓库一致
- 公开 x86_64 组合包在临时 HOME 中通过实际安装、Mihomo `v1.19.34` 启动、离线 GeoSite 校验、配置权限、退出清理与损坏内核/数据修复；未操作当前用户实际代理或 TUN
- 镜像 `/latest-version` 返回 `v1.8.0`，`/install.sh` 的 `release_version` 为 `v1.8.0`

### v1.8.1 本地验证 · 2026-12-02

- 修复应用内更新重启及并发启动双开 `mihomo` 竞态：附着态 `restart_app` 重启后台服务后先 `wait_ready()` 等待 `core/controller.sock` 就绪再 `exec` 新版 TUI；前台 `service::open()` 在检测到 `active`/`activating` 后台服务时先等待就绪；新增独立 `core.lock` 串行锁避免与 `workspace.lock` 死锁并防止双进程并发覆盖 `controller.sock` 与顺延端口
- 新增 `open_waits_for_core_lock_and_attaches_to_started_unix_controller` 与 `wait_ready_waits_until_secret_and_unix_socket_appear` 回归测试，补齐新增错误文案三语翻译
- `sh -n scripts/install.sh`、14 项安装脚本测试、18 项镜像 Worker 测试、`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（153 项通过）、`cargo build --locked --release` 与真实归档更新器 ignored 测试全部通过
- x86_64 musl 静态构建与 `scripts/package-linux.sh` 打包通过，临时 HOME 经 `scripts/test-release.py` 安装 `1.8.1` 并完成 Mihomo `v1.19.34` 启动、离线 GeoSite 校验、私有权限、损坏修复与退出清理；远端 CI 与发布结果单独记录

### v1.8.1 正式发布验收 · 2026-12-02

- 发布代码 `ee385b5` 与注释标签 `v1.8.1`；[master CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/46821542492)、[标签 CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/46821542732)、[Release](https://github.com/wty-yy/clash-verge-tui/actions/runs/46821542769)（ARM 镜像同步抖动重跑后）全部 success
- 双架构完成原生 musl 构建、静态链接检查与 Ubuntu 20.04 容器安装验证；[发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.8.1) 包含 x86_64 / aarch64 组合包、对应两个 SHA-256 文件和 `install.sh`
- 两个公开组合包重新下载后 SHA-256 与版本清单校验通过（应用 `1.8.1` / Mihomo `1.19.34` 与对应架构），发行版安装脚本与仓库一致
- 公开 x86_64 组合包在临时 HOME 中通过实际安装、Mihomo `v1.19.34` 启动、离线 GeoSite 校验、配置权限、退出清理与损坏内核/数据修复
- 镜像 `/latest-version` 返回 `v1.8.1`，`/install.sh` 的 `release_version` 为 `v1.8.1`

### v1.8.2 本地验证 · 2026-12-07

- 修复 Mihomo `unified-delay` 默认未写入运行配置导致延迟测速计入完整握手（约 4–6 RTT）的问题：将 `unified_delay: "开启"` 纳入 `network::default_runtime_fields()` 与 `settings.rs` 对齐，并将 `RUNTIME_DEFAULTS_VERSION` 升级至 `"2"`
- `workspace::apply_runtime_defaults` 改为按版本号分段迁移，已有 v1 工作区（及旧备份恢复）在不覆盖用户自定义 `mode` / `dns` / 端口 / TUN 且保留显式 `unified-delay: false` 退出的前提下自动启用 `unified-delay: true`
- 新增 `v1_workspace_migrates_unified_delay_without_resetting_user_settings` 回归测试，并在 `tests/network_platform.rs`、`tests/workspace.rs` 与 `scripts/test-release.py` 补齐 `unified-delay: true` 断言
- `sh -n scripts/install.sh`、14 项安装脚本测试、18 项镜像 Worker 测试、`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（154 项通过）、`cargo build --locked --release` 与真实归档更新器 ignored 测试全部通过
- x86_64 musl 静态构建与 `scripts/package-linux.sh` 打包通过，临时 HOME 经 `scripts/test-release.py` 安装 `1.8.2` 并完成 Mihomo `v1.19.34` 启动、`unified-delay: true` 清单校验、离线 GeoSite 校验、私有权限、损坏修复与退出清理；远端 CI 与发布结果单独记录

### v1.8.2 正式发布验收 · 2026-12-07

- 发布代码 `d1d5113` 与注释标签 `v1.8.2`；[master CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/47763594868)、[标签 CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/47763594653)、[Release](https://github.com/wty-yy/clash-verge-tui/actions/runs/47763594774) 全部 success
- 双架构完成原生 musl 构建、静态链接检查与 Ubuntu 20.04 容器安装验证；[发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.8.2) 包含 x86_64 / aarch64 组合包、对应两个 SHA-256 文件和 `install.sh`
- 两个公开组合包重新下载后 SHA-256 与版本清单校验通过（应用 `1.8.2` / Mihomo `1.19.34` / `static` 与对应架构），发行版安装脚本与仓库一致
- 公开 x86_64 组合包在临时 HOME 中通过实际安装、Mihomo `v1.19.34` 启动、`unified-delay: true` 校验、离线 GeoSite 校验、配置权限、退出清理与损坏内核/数据修复
- 镜像 `/latest-version` 返回 `v1.8.2`，`/install.sh` 的 `release_version` 为 `v1.8.2`

### v1.8.3 本地验证 · 2026-12-16

- 固定内核升级至 Mihomo `v1.19.35`，核对 GitHub Release 官方摘要及 `x86_64` / `aarch64` 归档与解压二进制双重 SHA-256，同步更新 `src/core_manager.rs`、`scripts/package-linux.sh`、`scripts/install.sh`、测试、翻译与文档；`x86_64` 二进制通过 `scripts/check-static.sh` 静态链接检查，项目镜像 `/core/v1.19.35/mihomo-linux-amd64-v1.19.35.gz` 返回 HTTP 200
- `sh -n scripts/install.sh`、14 项安装脚本测试、18 项镜像 Worker 测试、`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（154 项通过）、`cargo build --locked --release` 与真实归档更新器 ignored 测试全部通过
- x86_64 musl 静态构建与 `scripts/package-linux.sh` 打包通过，临时 HOME 经 `scripts/test-release.py` 安装 `1.8.3` 并完成 Mihomo `v1.19.35` 启动、`unified-delay: true` 清单校验、离线 GeoSite 校验、私有权限、损坏修复与退出清理；远端 CI 与发布结果单独记录

### v1.8.3 正式发布验收 · 2026-12-16

- 发布代码 `2c0e5e0` 与注释标签 `v1.8.3`；[master CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/49724096362)、[标签 CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/49724096323)、[Release](https://github.com/wty-yy/clash-verge-tui/actions/runs/49724096388)（x86_64 Ubuntu 20.04 容器步骤抖动重跑后）全部 success
- 双架构完成原生 musl 构建、静态链接检查与 Ubuntu 20.04 容器安装验证；[发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.8.3) 包含 x86_64 / aarch64 组合包、对应两个 SHA-256 文件和 `install.sh`
- 两个公开组合包重新下载后 SHA-256 与版本清单校验通过（应用 `1.8.3` / Mihomo `1.19.35` / `static` 与对应架构），发行版安装脚本与仓库一致
- 公开 x86_64 组合包在临时 HOME 中通过实际安装、Mihomo `v1.19.35` 启动、`unified-delay: true` 校验、离线 GeoSite 校验、配置权限、退出清理与损坏内核/数据修复
- 镜像 `/latest-version` 返回 `v1.8.3`，`/install.sh` 的 `release_version` 为 `v1.8.3`

### v1.8.4 本地验证 · 2026-12-29

- 修复系统代理在缺少 `system-proxy-backup.json` 或历史备份已指向本机端口时关闭无效的问题：`SystemProxy::disable()` 先恢复自有备份，若 GNOME 仍指向当前客户端代理则显式将 `mode` 置为 `none`，同时保留外部代理并同步设置页状态
- 订阅导入/刷新、应用检查更新/下载与源码构建内核下载默认优先 `no_proxy` 直连，仅在直连失败时自动依次回退本机运行中的 Mihomo 代理与不重复的环境变量代理（单订阅显式代理保持原行为）；补齐新增错误文案三语翻译
- 新增 `gnome_proxy_disable_turns_off_stale_matching_proxy_without_backup_and_preserves_external`、`subscription_fetch_tries_direct_first_then_falls_back_to_proxy`、`update_check_tries_direct_first_then_falls_back_to_proxy` 与 `update_download_tries_direct_first_then_falls_back_to_proxy` 回归测试
- `sh -n scripts/install.sh`、14 项安装脚本测试、18 项镜像 Worker 测试、`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（158 项通过）、`cargo build --locked --release` 与真实归档更新器 ignored 测试全部通过
- x86_64 musl 静态构建与 `scripts/package-linux.sh` 打包通过，临时 HOME 经 `scripts/test-release.py` 安装 `1.8.4` 并完成 Mihomo `v1.19.35` 启动、`unified-delay: true` 清单校验、离线 GeoSite 校验、私有权限、损坏修复与退出清理；远端 CI 与发布结果单独记录

### v1.8.4 正式发布验收 · 2026-12-29

- 发布代码 `ce615ea` 与注释标签 `v1.8.4`；[master CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/52480090465)、[标签 CI](https://github.com/wty-yy/clash-verge-tui/actions/runs/52480091062)、[Release](https://github.com/wty-yy/clash-verge-tui/actions/runs/52480091028) 全部一次 success
- 双架构完成原生 musl 构建、静态链接检查与 Ubuntu 20.04 容器安装验证；[发行页](https://github.com/wty-yy/clash-verge-tui/releases/tag/v1.8.4) 包含 x86_64 / aarch64 组合包、对应两个 SHA-256 文件和 `install.sh`
- 两个公开组合包重新下载后 SHA-256 与版本清单校验通过（应用 `1.8.4` / Mihomo `1.19.35` / `static` 与对应架构），发行版安装脚本与仓库一致
- 公开 x86_64 组合包在临时 HOME 中通过实际安装、Mihomo `v1.19.35` 启动、`unified-delay: true` 校验、离线 GeoSite 校验、配置权限、退出清理与损坏内核/数据修复
- 镜像 `/latest-version` 返回 `v1.8.4`，`/install.sh` 的 `release_version` 为 `v1.8.4`
