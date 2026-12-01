use crate::{
    app::{Action, App, HomeFocus, Modal, SaveTarget},
    live::PendingKind,
    locale::{self, t, tr},
    model::Page,
    settings::Kind,
};
use ratatui::{prelude::*, widgets::*};
use std::collections::HashMap;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

#[derive(Clone, Copy)]
struct Palette {
    bg: Color,
    panel: Color,
    raised: Color,
    pill: Color,
    border: Color,
    text: Color,
    muted: Color,
    accent: Color,
    on_accent: Color,
    green: Color,
    yellow: Color,
    red: Color,
    cyan: Color,
}

impl Palette {
    fn new(app: &App) -> Self {
        let light = app.state.value("theme") == "浅色";
        let accent_key = app.state.value("accent");
        if light {
            let (accent, raised) = match accent_key {
                "青色" => (Color::Rgb(13, 128, 124), Color::Rgb(218, 242, 240)),
                "蓝色" => (Color::Rgb(37, 99, 235), Color::Rgb(221, 234, 254)),
                _ => (Color::Rgb(102, 66, 208), Color::Rgb(233, 227, 252)),
            };
            Self {
                bg: Color::Rgb(242, 244, 250),
                panel: Color::Rgb(255, 255, 255),
                raised,
                pill: Color::Rgb(235, 239, 248),
                border: Color::Rgb(203, 210, 225),
                text: Color::Rgb(28, 34, 52),
                muted: Color::Rgb(92, 102, 126),
                accent,
                on_accent: Color::Rgb(255, 255, 255),
                green: Color::Rgb(15, 132, 102),
                yellow: Color::Rgb(166, 98, 12),
                red: Color::Rgb(204, 46, 72),
                cyan: Color::Rgb(14, 116, 144),
            }
        } else {
            let (accent, raised, on_accent) = match accent_key {
                "青色" => (
                    Color::Rgb(45, 212, 191),
                    Color::Rgb(22, 52, 58),
                    Color::Rgb(12, 24, 28),
                ),
                "蓝色" => (
                    Color::Rgb(96, 165, 250),
                    Color::Rgb(28, 43, 71),
                    Color::Rgb(12, 20, 36),
                ),
                _ => (
                    Color::Rgb(177, 155, 255),
                    Color::Rgb(41, 36, 66),
                    Color::Rgb(18, 15, 32),
                ),
            };
            Self {
                bg: Color::Rgb(15, 18, 27),
                panel: Color::Rgb(22, 26, 39),
                raised,
                pill: Color::Rgb(30, 36, 54),
                border: Color::Rgb(49, 57, 79),
                text: Color::Rgb(230, 234, 245),
                muted: Color::Rgb(140, 151, 178),
                accent,
                on_accent,
                green: Color::Rgb(82, 219, 176),
                yellow: Color::Rgb(245, 194, 107),
                red: Color::Rgb(248, 113, 133),
                cyan: Color::Rgb(92, 207, 230),
            }
        }
    }
}

fn block(title: impl Into<String>, p: Palette) -> Block<'static> {
    let title = title.into();
    let base = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.border))
        .title_style(Style::default().fg(p.muted).bold())
        .style(Style::default().bg(p.panel));
    if title.is_empty() {
        base
    } else {
        base.title(format!(" {} ", tr(&title)))
    }
}

fn text(f: &mut Frame, r: Rect, s: impl Into<Text<'static>>, color: Color) {
    let r = r.intersection(f.area());
    if r.width == 0 || r.height == 0 {
        return;
    }
    f.render_widget(Paragraph::new(s).style(Style::default().fg(color)), r);
}

fn inset(r: Rect, x: u16, y: u16) -> Rect {
    r.inner(Margin::new(x, y))
}

fn line_area(r: Rect, y: u16, h: u16) -> Rect {
    Rect::new(
        r.x,
        r.y.saturating_add(y),
        r.width,
        h.min(r.height.saturating_sub(y)),
    )
}

fn button(
    f: &mut Frame,
    app: &mut App,
    r: Rect,
    label: &str,
    action: Action,
    p: Palette,
    primary: bool,
) {
    let r = r.intersection(f.area());
    if r.width == 0 || r.height == 0 {
        return;
    }
    let style = if primary {
        Style::default().fg(p.on_accent).bg(p.accent).bold()
    } else {
        Style::default().fg(p.text).bg(p.pill)
    };
    f.render_widget(Paragraph::new(label.to_string()).centered().style(style), r);
    app.hits.push((r, action));
}

fn tab_button(
    f: &mut Frame,
    app: &mut App,
    r: Rect,
    label: &str,
    action: Action,
    p: Palette,
    active: bool,
) {
    let r = r.intersection(f.area());
    if r.width == 0 || r.height == 0 {
        return;
    }
    let style = if active {
        Style::default().fg(p.on_accent).bg(p.accent).bold()
    } else {
        Style::default().fg(p.muted).bg(p.pill)
    };
    f.render_widget(Paragraph::new(label.to_string()).centered().style(style), r);
    app.hits.push((r, action));
}

fn toolbar_button(f: &mut Frame, app: &mut App, r: Rect, label: &str, action: Action, p: Palette) {
    let r = r.intersection(f.area());
    if r.width == 0 || r.height == 0 {
        return;
    }
    let line = if let Some((key, rest)) = label.split_once(' ') {
        Line::from(vec![
            Span::styled(format!(" {key}"), Style::default().fg(p.accent).bold()),
            Span::styled(format!(" {rest} "), Style::default().fg(p.text)),
        ])
    } else {
        Line::from(Span::styled(
            format!(" {label} "),
            Style::default().fg(p.text),
        ))
    };
    f.render_widget(
        Paragraph::new(line)
            .centered()
            .style(Style::default().bg(p.pill)),
        r,
    );
    app.hits.push((r, action));
}

fn status_color(status: &str, p: Palette) -> Color {
    if status.contains("失败")
        || status.contains("错误")
        || status.contains("拒绝")
        || status.contains("占用")
        || status.contains("无效")
        || status.contains("无法")
        || status.contains("不能为空")
        || status.contains("不存在")
        || status.contains("损坏")
        || status.contains("中断")
        || status.contains("超时")
        || status.contains("需要")
    {
        p.red
    } else if status.starts_with("欢迎使用") {
        p.green
    } else if status.contains("正在")
        || status.contains("等待")
        || status.contains("未连接")
        || status.contains("离线")
        || status.contains("请先")
        || status.contains("暂停")
        || status.contains("取消")
        || status.contains("仅在")
        || status.contains("未找到")
    {
        p.yellow
    } else {
        p.green
    }
}

fn short_version(version: &str) -> &str {
    let trimmed = version.trim();
    trimmed.split_whitespace().next().unwrap_or(trimmed)
}

fn pad_label(label: &str, target_width: usize) -> String {
    let w = label.width();
    if w >= target_width {
        label.to_string()
    } else {
        format!("{label}{}", " ".repeat(target_width - w))
    }
}

const SHELL_MIN_WIDTH: u16 = 76;
const SHELL_MIN_HEIGHT: u16 = 24;
const TINY_WIDTH: u16 = 20;
const TINY_HEIGHT: u16 = 6;

fn nav_width(app: &App, compact: bool) -> u16 {
    if app.language == locale::Language::English {
        if compact {
            20
        } else {
            25
        }
    } else if compact {
        17
    } else {
        23
    }
}

fn nav_brief(app: &App) -> String {
    let marker = if let Some(pending) = app.pending_view() {
        format!("{} LIVE", pending.spinner)
    } else {
        match &app.live {
            Some(live) if live.connected => "● LIVE".into(),
            Some(live) if !live.ever_connected => format!("{} LIVE", app.spinner_frame()),
            Some(_) => "○ LIVE".into(),
            None => "● DEMO".into(),
        }
    };
    format!(
        "{}/{} {} · {}",
        app.page.index() + 1,
        Page::ALL.len(),
        app.page.localized_title(app.language),
        marker
    )
}

fn minimal(f: &mut Frame, app: &mut App, area: Rect, p: Palette) {
    text(
        f,
        line_area(area, 0, 1),
        format!("CLASH VERGE TUI · v{}", env!("CARGO_PKG_VERSION")),
        p.accent,
    );
    if area.height >= 2 {
        text(
            f,
            line_area(area, 1, 1),
            format!(
                "{} {} / {}",
                app.page.index() + 1,
                app.page.localized_title(app.language),
                app.page.slug().to_uppercase()
            ),
            p.text,
        );
    }
    if area.height >= 3 {
        if let Some(pending) = app.pending_view() {
            text(
                f,
                line_area(area, 2, 1),
                format!("{} {}", pending.spinner, pending.summary),
                p.cyan,
            );
        } else {
            text(
                f,
                line_area(area, 2, 1),
                tr(&app.status),
                status_color(&app.status, p),
            );
        }
    }
    if area.height >= 4 {
        text(f, line_area(area, 3, 1), t("Enter 操作 · q 退出"), p.muted);
    }
}

pub fn draw(f: &mut Frame, app: &mut App) {
    let _language = locale::use_language(app.language);
    let p = Palette::new(app);
    let area = f.area();
    app.hits.clear();
    f.render_widget(
        Block::default().style(Style::default().bg(p.bg).fg(p.text)),
        area,
    );
    if area.width < TINY_WIDTH || area.height < TINY_HEIGHT {
        minimal(f, app, area, p);
        return;
    }
    let compact = area.width < 100 || app.state.value("compact") == "开启";
    let full = area.width >= SHELL_MIN_WIDTH && area.height >= SHELL_MIN_HEIGHT;
    let (main, narrow) = if full {
        let shell = Layout::horizontal([
            Constraint::Length(nav_width(app, compact)),
            Constraint::Min(0),
        ])
        .split(area);
        sidebar(f, app, shell[0], p, compact);
        (inset(shell[1], 2, 1), false)
    } else {
        (inset(area, 1, 0), true)
    };
    let show_desc = !narrow || main.height >= 15;
    let show_banner = !narrow || main.height >= 11;
    let show_status = main.height >= 7;
    let parts = Layout::vertical([
        Constraint::Length(if narrow { 1 + u16::from(show_desc) } else { 4 }),
        Constraint::Length(u16::from(show_banner)),
        Constraint::Min(1),
        Constraint::Length(u16::from(show_status)),
        Constraint::Length(1),
    ])
    .split(main);

    let pending = app.pending_view();
    let title_text = app.page.localized_title(app.language);
    let slug_text = format!("  / {}", app.page.slug().to_uppercase());
    let heading_width = (title_text.width() + slug_text.width()) as u16;
    let heading = Line::from(vec![
        Span::styled(title_text, Style::default().fg(p.text).bold()),
        Span::styled(slug_text, Style::default().fg(p.muted)),
    ]);
    text(f, line_area(parts[0], 0, 1), heading, p.text);
    if show_desc {
        text(
            f,
            line_area(parts[0], if narrow { 1 } else { 2 }, 1),
            app.page.localized_description(app.language),
            p.muted,
        );
    }

    // Dynamic right-aligned status pill in the header.
    let (badge_label, badge_style) = if let Some(ref pv) = pending {
        (
            format!(" {} {} ", pv.spinner, t("LIVE · 处理中")),
            Style::default().fg(p.cyan).bg(p.raised).bold(),
        )
    } else if let Some(live) = &app.live {
        if live.connected {
            let ver = short_version(&live.version);
            let label = if !ver.is_empty() && parts[0].width >= 56 {
                format!(" ● LIVE · {ver} ")
            } else {
                format!(" {} ", t("● LIVE / 已连接 mihomo"))
            };
            (label, Style::default().fg(p.green).bg(p.pill).bold())
        } else if !live.ever_connected {
            (
                format!(" {} {} ", app.spinner_frame(), t("LIVE · 正在连接")),
                Style::default().fg(p.cyan).bg(p.raised).bold(),
            )
        } else {
            (
                format!(" {} {} ", app.spinner_frame(), t("LIVE · 重连中")),
                Style::default().fg(p.red).bg(p.raised).bold(),
            )
        }
    } else {
        (
            format!(" {} ", t("● DEMO  /  未连接 mihomo")),
            Style::default().fg(p.yellow).bg(p.pill),
        )
    };
    let badge_width = badge_label.width() as u16;
    if parts[0].width > heading_width.saturating_add(badge_width).saturating_add(2) {
        let badge_rect = Rect::new(
            parts[0].right().saturating_sub(badge_width),
            parts[0].y,
            badge_width,
            1,
        );
        f.render_widget(
            Paragraph::new(badge_label).style(badge_style),
            badge_rect.intersection(f.area()),
        );
    }

    if show_banner {
        if let Some(ref pv) = pending {
            let mut spans = vec![
                Span::styled(
                    format!(" {} {} ", pv.spinner, t("处理中")),
                    Style::default().fg(p.on_accent).bg(p.cyan).bold(),
                ),
                Span::styled(
                    format!("  {}", pv.summary),
                    Style::default().fg(p.text).bg(p.raised).bold(),
                ),
            ];
            if !pv.elapsed_text.is_empty() {
                spans.push(Span::styled(
                    format!("  ({})", pv.elapsed_text),
                    Style::default().fg(p.cyan).bg(p.raised),
                ));
            }
            f.render_widget(
                Paragraph::new(Line::from(spans)).style(Style::default().bg(p.raised)),
                parts[1].intersection(f.area()),
            );
        } else if let Some(live) = &app.live {
            if !live.connected {
                let (tag, bg, fallback) = if live.ever_connected {
                    (t("连接中断"), p.red, t("正在尝试重新连接 mihomo…"))
                } else {
                    (t("正在启动"), p.cyan, t("正在等待 mihomo 控制器就绪…"))
                };
                let detail = if live.error.is_empty() {
                    fallback.to_string()
                } else {
                    tr(&live.error)
                };
                let line = Line::from(vec![
                    Span::styled(
                        format!(" {} {} ", app.spinner_frame(), tag),
                        Style::default().fg(p.on_accent).bg(bg).bold(),
                    ),
                    Span::styled(format!("  {detail}"), Style::default().fg(p.text)),
                ]);
                f.render_widget(
                    Paragraph::new(line).style(Style::default().bg(p.raised)),
                    parts[1].intersection(f.area()),
                );
            } else {
                let mode_name = [t("规则"), t("全局"), t("直连")][app.state.mode.min(2)];
                let port = app.state.value("mixed_port");
                let tun_on = app.state.value("tun") == "开启";
                let info = if parts[1].width >= 48 {
                    locale::format(
                        "  模式 {}  ·  端口 {}  ·  TUN {}",
                        &[
                            mode_name.to_string(),
                            port.to_string(),
                            if tun_on { t("开启") } else { t("关闭") }.to_string(),
                        ],
                    )
                } else {
                    locale::format(
                        "  模式 {}  ·  端口 {}",
                        &[mode_name.to_string(), port.to_string()],
                    )
                };
                let banner = Line::from(vec![
                    Span::styled(
                        t(" 真实内核 "),
                        Style::default().fg(p.green).bg(p.raised).bold(),
                    ),
                    Span::styled(info, Style::default().fg(p.muted)),
                ]);
                text(f, parts[1], banner, p.muted);
            }
        } else {
            let banner = Line::from(vec![
                Span::styled(
                    t(" 演示工作区 "),
                    Style::default().fg(p.yellow).bg(p.raised).bold(),
                ),
                Span::styled(
                    t("  所有网络数据为示例 · 操作仅保存在本地"),
                    Style::default().fg(p.muted),
                ),
            ]);
            text(f, parts[1], banner, p.muted);
        }
    }

    if app.page == Page::Home {
        home(f, app, parts[2], p);
    } else {
        page(f, app, parts[2], p);
    }

    if show_status {
        if let Some(ref pv) = pending {
            let mut spans = vec![
                Span::styled(
                    format!("{} ", pv.spinner),
                    Style::default().fg(p.cyan).bold(),
                ),
                Span::styled(pv.summary.clone(), Style::default().fg(p.cyan)),
            ];
            if !pv.elapsed_text.is_empty() {
                spans.push(Span::styled(
                    format!(" ({})", pv.elapsed_text),
                    Style::default().fg(p.muted),
                ));
            }
            text(f, line_area(parts[3], 0, 1), Line::from(spans), p.cyan);
        } else {
            let color = status_color(&app.status, p);
            text(f, line_area(parts[3], 0, 1), tr(&app.status), color);
        }
    }

    let vim = app.state.value("vim") == "开启";
    let vertical = if vim {
        t("↑↓ / j/k 选择")
    } else {
        t("↑↓ 选择")
    };
    let scope = if app.page == Page::Home {
        t("焦点")
    } else {
        t("分组")
    };
    let horizontal = if app.page == Page::Home || !app.tabs().is_empty() {
        format!("  {} {scope}", if vim { "←→ / h/l" } else { "←→ / Tab" })
    } else {
        String::new()
    };
    let keys = locale::format(
        "{vertical}{horizontal}  Enter/双击 操作  ? 帮助  q 退出",
        &[vertical.to_string(), horizontal.to_string()],
    );
    if narrow {
        let hint_line = Line::from(vec![
            Span::styled(nav_brief(app), Style::default().fg(p.accent).bold()),
            Span::styled(
                format!("  ·  {}  ·  {keys}", t("1–8 切换")),
                Style::default().fg(p.muted),
            ),
        ]);
        text(f, parts[4], hint_line, p.muted);
    } else {
        text(f, parts[4], keys, p.muted);
    }
    if app.modal.is_some() {
        app.hits.clear();
        modal(f, app, area, p);
    }
}

fn sidebar(f: &mut Frame, app: &mut App, r: Rect, p: Palette, compact: bool) {
    f.render_widget(
        Block::default()
            .borders(Borders::RIGHT)
            .border_style(Style::default().fg(p.border))
            .style(Style::default().bg(p.panel)),
        r,
    );
    let x = r.x + 2;
    let w = r.width.saturating_sub(4);
    text(
        f,
        Rect::new(x, 2, w, 1),
        Line::from(Span::styled("CLASH", Style::default().fg(p.accent).bold())),
        p.accent,
    );
    text(
        f,
        Rect::new(x, 3, w, 1),
        Line::from(Span::styled(
            "VERGE TUI",
            Style::default().fg(p.text).bold(),
        )),
        p.text,
    );
    text(f, Rect::new(x, 5, w, 1), "TERMINAL / 01", p.muted);
    let item_height = if r.height >= 32 { 3 } else { 2 };
    let nav_top = r.y + 7;
    let tight_en = compact && app.language == locale::Language::English;
    for (i, page) in Page::ALL.into_iter().enumerate() {
        let selected = app.page == page;
        let row = Rect::new(
            r.x + 1,
            nav_top + i as u16 * item_height,
            r.width - 2,
            item_height,
        );
        let style = Style::default()
            .fg(if selected { p.accent } else { p.muted })
            .bg(if selected { p.raised } else { p.panel });
        let outline = if selected {
            Block::default()
                .borders(if item_height == 3 {
                    Borders::ALL
                } else {
                    Borders::LEFT
                })
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(p.accent))
        } else {
            Block::default()
        };
        f.render_widget(outline.style(style), row);
        let label = if tight_en {
            format!(" {} {}", i + 1, page.localized_title(app.language))
        } else {
            format!(" {}  {}", i + 1, page.localized_title(app.language))
        };
        f.render_widget(
            Paragraph::new(label).style(style.add_modifier(if selected {
                Modifier::BOLD
            } else {
                Modifier::empty()
            })),
            Rect::new(row.x + 1, row.y + item_height / 2, row.width - 2, 1),
        );
        // Include padding and the outline, not just the text line, in the hit target.
        app.hits.push((row, Action::Page(page)));
    }
    let nav_bottom = nav_top + Page::ALL.len() as u16 * item_height;
    if r.bottom().saturating_sub(9) >= nav_bottom {
        text(
            f,
            Rect::new(x, r.bottom() - 9, w, 1),
            "─".repeat(w as usize),
            p.border,
        );
        let (status_label, status_fg) = if let Some(pv) = app.pending_view() {
            (format!("{}  {}", pv.spinner, t("内核处理中")), p.cyan)
        } else {
            match &app.live {
                Some(l) if l.connected => (t("●  内核已连接").to_string(), p.green),
                Some(l) if !l.ever_connected => (
                    format!("{}  {}", app.spinner_frame(), t("正在连接")),
                    p.cyan,
                ),
                Some(_) => (format!("{}  {}", app.spinner_frame(), t("等待重连")), p.red),
                None => (t("○  内核未连接").to_string(), p.yellow),
            }
        };
        text(
            f,
            Rect::new(x, r.bottom() - 7, w, 1),
            status_label,
            status_fg,
        );
        text(
            f,
            Rect::new(x, r.bottom() - 5, w, 1),
            if app.live.is_some() {
                "MIHOMO / LIVE"
            } else if compact {
                "UI PREVIEW"
            } else {
                t("本地演示 · 独立状态")
            },
            p.muted,
        );
    }
    if r.bottom().saturating_sub(3) >= nav_bottom {
        text(
            f,
            Rect::new(x, r.bottom() - 3, w, 1),
            format!("v{}", env!("CARGO_PKG_VERSION")),
            p.accent,
        );
    }
}

fn resample(history: &[u64], width: usize) -> Vec<u64> {
    if history.is_empty() || width == 0 {
        return Vec::new();
    }
    if width == 1 {
        return vec![*history.last().unwrap()];
    }
    (0..width)
        .map(|column| {
            let position = column as f64 * (history.len() - 1) as f64 / (width - 1) as f64;
            let left = position.floor() as usize;
            let right = (left + 1).min(history.len() - 1);
            let fraction = position - left as f64;
            (history[left] as f64 * (1.0 - fraction) + history[right] as f64 * fraction).round()
                as u64
        })
        .collect()
}

const TRAFFIC_GRAPH_MAX: u64 = 100 * 1024 * 1024;

fn traffic_values(app: &App) -> [(String, String, String); 3] {
    let down = 2.40 + (app.tick % 19) as f64 / 10.0;
    let up = 128 + app.tick % 80;
    if let Some(live) = &app.live {
        [
            (
                t("下载速率").to_string(),
                live.down_rate
                    .map(|v| format!("{}/s", crate::live::bytes(v)))
                    .unwrap_or(t("等待采样").into()),
                locale::format(
                    "累计 {}",
                    &[crate::live::bytes(live.downloaded).to_string()],
                ),
            ),
            (
                t("上传速率").to_string(),
                live.up_rate
                    .map(|v| format!("{}/s", crate::live::bytes(v)))
                    .unwrap_or(t("等待采样").into()),
                locale::format("累计 {}", &[crate::live::bytes(live.uploaded).to_string()]),
            ),
            (
                t("活动连接").to_string(),
                locale::format("{} 会话", &[format!("{}", app.state.connections.len())]),
                if app.state.value("memory") == "开启" {
                    live.memory
                        .map(|v| locale::format("内存 {}", &[crate::live::bytes(v).to_string()]))
                        .unwrap_or(t("内核未提供内存数据").into())
                } else {
                    t("内存显示已关闭").into()
                },
            ),
        ]
    } else {
        [
            (
                t("下载速率 · 演示").to_string(),
                format!("{down:.2} MiB/s"),
                t("累计  1.82 GiB").to_string(),
            ),
            (
                t("上传速率 · 演示").to_string(),
                format!("{up} KiB/s"),
                t("累计  248.6 MiB").to_string(),
            ),
            (
                t("活动连接 · 演示").to_string(),
                locale::format("{} 会话", &[format!("{}", app.state.connections.len())]),
                if app.state.value("memory") == "开启" {
                    t("内存  48.2 MiB")
                } else {
                    t("内存显示已关闭")
                }
                .to_string(),
            ),
        ]
    }
}

fn traffic_graph(f: &mut Frame, app: &App, r: Rect, p: Palette) {
    f.render_widget(
        block(
            if app.live.is_some() {
                t("流量趋势 / 最近 60 个采样")
            } else {
                t("流量趋势 / 最近 60 个采样 · 演示")
            },
            p,
        ),
        r,
    );
    if app.state.value("traffic_graph") == "开启" {
        let inner = inset(r, 2, 1);
        let lines = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).split(inner);
        let history: Vec<u64> = if let Some(live) = &app.live {
            live.history.iter().copied().collect()
        } else {
            (0..60)
                .map(|i| {
                    let n = (i + app.tick) % 60;
                    15 + (n * 17 % 31) + if (20..35).contains(&n) { 35 } else { 0 }
                })
                .collect()
        };
        // Preserve the same history interval at every terminal width.
        let max = if app.live.is_some() {
            TRAFFIC_GRAPH_MAX
        } else {
            90
        };
        let visible: Vec<u64> = history.iter().map(|value| (*value).min(max)).collect();
        let data = resample(&visible, lines[0].width as usize);
        f.render_widget(
            Sparkline::default()
                .data(&data)
                .max(max)
                .style(Style::default().fg(p.green)),
            lines[0],
        );
        let labels =
            Layout::horizontal([Constraint::Min(0), Constraint::Length(14)]).split(lines[1]);
        text(
            f,
            labels[0],
            if app.live.is_some() {
                format!("-{}", history.len())
            } else {
                "-60".into()
            },
            p.muted,
        );
        f.render_widget(
            Paragraph::new(t("现在   ↓ 下载"))
                .right_aligned()
                .style(Style::default().fg(p.muted)),
            labels[1],
        );
    } else {
        text(
            f,
            inset(r, 2, 1),
            t("流量图已关闭 · 设置 → 界面 → 外观与布局"),
            p.muted,
        );
    }
}

fn quick_controls(
    f: &mut Frame,
    app: &mut App,
    r: Rect,
    p: Palette,
    focused: bool,
    title: &'static str,
) {
    let mut b = block(title, p).border_style(Style::default().fg(if focused {
        p.accent
    } else {
        p.border
    }));
    if focused {
        b = b.title_style(Style::default().fg(p.accent).bold());
    }
    f.render_widget(b, r);
    let inner = inset(r, 2, 1);
    let rows = app.rows();
    let offset = app
        .selected
        .saturating_sub(inner.height.saturating_sub(1) as usize);
    let max_label = rows
        .iter()
        .map(|row| row.cells[0].width())
        .max()
        .unwrap_or(10)
        .min(inner.width.saturating_sub(12) as usize)
        .max(8);
    let spinner = app.spinner_frame();
    for (i, row) in rows
        .iter()
        .enumerate()
        .skip(offset)
        .take(inner.height as usize)
    {
        let selected = focused && i == app.selected;
        let busy = app.is_home_row_busy(row.id);
        let label = pad_label(&row.cells[0], max_label);
        let (val_text, val_style) = if busy {
            (
                format!("  {spinner} {}", row.cells[1]),
                Style::default().fg(p.cyan).bold(),
            )
        } else if row.cells[1] == t("开启") {
            (
                format!("  {}", row.cells[1]),
                Style::default().fg(p.green).bold(),
            )
        } else if row.cells[1] == t("关闭") || row.cells[1] == t("查看") {
            (format!("  {}", row.cells[1]), Style::default().fg(p.muted))
        } else {
            (
                format!("  {}", row.cells[1]),
                Style::default().fg(p.accent).add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
            )
        };
        let line = Line::from(vec![
            Span::styled(
                if selected { "› " } else { "  " },
                Style::default().fg(p.accent).bold(),
            ),
            Span::styled(
                label,
                Style::default().fg(p.text).add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
            ),
            Span::styled(val_text, val_style),
        ]);
        let rect = line_area(inner, (i - offset) as u16, 1);
        f.render_widget(
            Paragraph::new(line).style(Style::default().bg(if selected {
                p.raised
            } else {
                p.panel
            })),
            rect,
        );
        app.hits.push((rect, Action::Select(i)));
    }
}

fn profile_usage(app: &App) -> String {
    let index = app.state.active_profile;
    if let Some(live) = &app.live {
        live.profiles
            .get(index)
            .map(|p| p.usage_label())
            .unwrap_or(t("外部内核管理").into())
    } else if let Some(profile) = app.state.profiles.get(index) {
        locale::format(
            "{} / {} GB · 示例配额",
            &[format!("{}", profile.used), format!("{}", profile.total)],
        )
    } else {
        String::new()
    }
}

fn home(f: &mut Frame, app: &mut App, r: Rect, p: Palette) {
    if app.application_update.visible() {
        let height = if r.height >= 10 { 3 } else { 1 };
        let parts = Layout::vertical([Constraint::Min(0), Constraint::Length(height)]).split(r);
        home_content(f, app, parts[0], p);
        application_update(f, app, parts[1], p);
    } else {
        home_content(f, app, r, p);
    }
}

fn application_update(f: &mut Frame, app: &mut App, r: Rect, p: Palette) {
    use crate::updater::Phase;
    let version = app
        .application_update
        .latest
        .as_ref()
        .map(|v| format!("v{v}"))
        .unwrap_or_default();
    let spinner = app.spinner_frame();
    let label = match &app.application_update.phase {
        Phase::Idle => return,
        Phase::Checking => format!("{spinner} {}", t("正在检查更新…")),
        Phase::Available => {
            if r.width < 50 {
                format!("{version} [u {}]", t("更新应用"))
            } else {
                format!("{} {version}  [u {}]", t("发现新版本"), t("立即更新"))
            }
        }
        Phase::Downloading { received, total } => {
            if let Some(total) = total.filter(|n| *n > 0) {
                format!(
                    "{spinner} {:.0}%  {} / {}  {} {version}",
                    *received as f64 / total as f64 * 100.0,
                    crate::live::bytes(*received),
                    crate::live::bytes(total),
                    t("正在下载")
                )
            } else {
                format!(
                    "{spinner} {} {version}  {}",
                    t("正在下载"),
                    crate::live::bytes(*received)
                )
            }
        }
        Phase::Verifying => format!("{spinner} {}", t("正在校验发行包…")),
        Phase::Installing => format!("{spinner} {}", t("正在安装更新…")),
        Phase::Installed(_) => format!("{version}  [u {}]", t("重启生效")),
        Phase::Failed(error) => format!("{}  [u {}]  {}", t("更新失败"), t("重试"), tr(error)),
    };
    let row = if r.height >= 3 {
        line_area(r, 1, 1)
    } else {
        line_area(r, 0, 1)
    };
    if app.application_update.phase.busy() {
        text(
            f,
            row,
            Line::from(Span::styled(label, Style::default().fg(p.cyan).bold())),
            p.cyan,
        );
    } else {
        button(
            f,
            app,
            row,
            &label,
            Action::UpdateApplication,
            p,
            app.home_focus == HomeFocus::Update,
        );
    }
    if r.height >= 3 {
        if let Phase::Downloading {
            received,
            total: Some(total),
        } = app.application_update.phase
        {
            if total > 0 {
                f.render_widget(
                    Gauge::default()
                        .ratio((received as f64 / total as f64).clamp(0.0, 1.0))
                        .label("")
                        .gauge_style(Style::default().fg(p.accent).bg(p.raised)),
                    line_area(r, 2, 1),
                );
            }
        }
    }
}

fn home_content(f: &mut Frame, app: &mut App, r: Rect, p: Palette) {
    if r.width < 50 || r.height < 14 || (app.application_update.visible() && r.height < 17) {
        return home_narrow(f, app, r, p);
    }
    let parts = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(5),
        Constraint::Length((r.height / 3).max(5)),
        Constraint::Min(0),
    ])
    .split(r);
    let cards = Layout::horizontal([
        Constraint::Percentage(34),
        Constraint::Percentage(33),
        Constraint::Percentage(33),
    ])
    .spacing(1)
    .split(parts[1]);
    let card_colors = [p.green, p.cyan, p.accent];
    let card_icons = ["↓ ", "↑ ", "⇄ "];
    for (i, (title, value, extra)) in traffic_values(app).into_iter().enumerate() {
        f.render_widget(block(title, p), cards[i]);
        let pad_x = if cards[i].width < 22 { 1 } else { 2 };
        let inner = inset(cards[i], pad_x, 1);
        let icon = if inner.width >= value.width() as u16 + 2 {
            card_icons[i]
        } else {
            ""
        };
        text(
            f,
            line_area(inner, 0, 1),
            Line::from(Span::styled(
                format!("{icon}{value}"),
                Style::default().fg(card_colors[i]).bold(),
            )),
            card_colors[i],
        );
        let extra = if inner.width < extra.width() as u16 {
            extra.replace("  ", " ")
        } else {
            extra
        };
        text(f, line_area(inner, 2, 1), extra, p.muted);
    }
    traffic_graph(f, app, parts[2], p);
    let bottom = Layout::horizontal([Constraint::Percentage(51), Constraint::Percentage(49)])
        .spacing(1)
        .split(parts[3]);
    let controls_focused = app.home_focus == HomeFocus::Controls;
    let profile_focused = app.home_focus == HomeFocus::Profile;
    quick_controls(f, app, bottom[0], p, controls_focused, "快捷控制 · ←");
    let mut profile_block = block(t("当前订阅 · →"), p)
        .border_style(Style::default().fg(if profile_focused { p.accent } else { p.border }));
    if profile_focused {
        profile_block = profile_block.title_style(Style::default().fg(p.accent).bold());
    }
    f.render_widget(profile_block, bottom[1]);
    app.hits
        .push((bottom[1], Action::HomeFocus(HomeFocus::Profile)));
    let inner = inset(bottom[1], 2, 1);
    let profile_busy = app.is_profile_busy(app.state.active_profile)
        || app.pending_view().is_some_and(|pv| {
            matches!(
                pv.kind,
                PendingKind::SwitchProfile
                    | PendingKind::RefreshProfile
                    | PendingKind::ApplyProfile
            )
        });
    let profile_title = if profile_busy {
        Line::from(vec![
            Span::styled(
                format!("{} ", app.spinner_frame()),
                Style::default().fg(p.cyan).bold(),
            ),
            Span::styled(
                app.active_profile_name(),
                Style::default().fg(p.cyan).bold(),
            ),
        ])
    } else {
        Line::from(Span::styled(
            app.active_profile_name(),
            Style::default().fg(p.text).bold(),
        ))
    };
    text(f, line_area(inner, 0, 1), profile_title, p.text);
    if app.state.profiles.get(app.state.active_profile).is_some() {
        text(f, line_area(inner, 2, 1), profile_usage(app), p.muted);
        let quota = app
            .live
            .as_ref()
            .and_then(|l| l.profiles.get(app.state.active_profile))
            .and_then(|p| p.usage())
            .map(|(used, total, _)| (used as f64 / total as f64).clamp(0.0, 1.0))
            .or_else(|| {
                if app.live.is_none() {
                    app.state
                        .profiles
                        .get(app.state.active_profile)
                        .map(|profile| {
                            (f64::from(profile.used) / f64::from(profile.total.max(1)))
                                .clamp(0.0, 1.0)
                        })
                } else {
                    None
                }
            });
        if let Some(ratio) = quota.filter(|_| inner.height > 5) {
            f.render_widget(
                Gauge::default()
                    .ratio(ratio)
                    .label(format!("{:.0}%", ratio * 100.0))
                    .gauge_style(Style::default().fg(p.accent).bg(p.raised)),
                line_area(inner, 4, 1),
            );
        }
    }
    if inner.height > 0 {
        button(
            f,
            app,
            line_area(inner, 6.min(inner.height - 1), 1),
            if profile_focused {
                t("› 进入订阅管理 ↵")
            } else {
                t("进入订阅管理 →")
            },
            Action::ProfileButton,
            p,
            profile_focused,
        );
    }
}

fn home_narrow(f: &mut Frame, app: &mut App, r: Rect, p: Palette) {
    let graph_rows = if r.height >= 11 { 4 } else { 0 };
    let profile_rows = if r.height >= 9 { 2 } else { 0 };
    let parts = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(graph_rows),
        Constraint::Min(3),
        Constraint::Length(profile_rows),
    ])
    .split(r);
    let values = traffic_values(app);
    text(
        f,
        parts[0],
        Line::from(vec![
            Span::styled(
                format!("↓ {}", values[0].1),
                Style::default().fg(p.green).bold(),
            ),
            Span::raw("   "),
            Span::styled(
                format!("↑ {}", values[1].1),
                Style::default().fg(p.cyan).bold(),
            ),
            Span::styled(format!("   {}", values[2].1), Style::default().fg(p.muted)),
        ]),
        p.text,
    );
    if graph_rows > 0 {
        traffic_graph(f, app, parts[1], p);
    }
    quick_controls(
        f,
        app,
        parts[2],
        p,
        app.home_focus == HomeFocus::Controls,
        "快捷控制",
    );
    if profile_rows > 0 {
        let focused = app.home_focus == HomeFocus::Profile;
        let profile_busy = app.is_profile_busy(app.state.active_profile);
        let prefix = if profile_busy {
            format!("{} ", app.spinner_frame())
        } else if focused {
            "› ".into()
        } else {
            "  ".into()
        };
        text(
            f,
            line_area(parts[3], 0, 1),
            Line::from(vec![
                Span::styled(
                    prefix,
                    Style::default()
                        .fg(if profile_busy { p.cyan } else { p.accent })
                        .bold(),
                ),
                Span::styled(
                    app.active_profile_name(),
                    Style::default()
                        .fg(if profile_busy { p.cyan } else { p.text })
                        .add_modifier(if focused || profile_busy {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                ),
            ]),
            p.text,
        );
        text(f, line_area(parts[3], 1, 1), profile_usage(app), p.muted);
        app.hits.push((parts[3], Action::ProfileButton));
    }
}

fn toolbar(app: &App) -> Vec<(&'static str, Action)> {
    if app.live.is_some() {
        return match app.page {
            Page::Proxies => vec![
                (t("Enter 选择"), Action::Activate),
                (t("r 测速"), Action::Key('r')),
                (t("s 排序"), Action::Key('s')),
                (t("m 模式"), Action::Key('m')),
                (t("c 解除固定"), Action::Key('c')),
            ],
            Page::Profiles if app.sub == 0 => vec![
                (t("a 链接导入"), Action::Key('a')),
                (t("e 编辑"), Action::Key('e')),
                (t("d 删除"), Action::Key('d')),
                (t("r 更新"), Action::Key('r')),
                ("v YAML", Action::Key('v')),
                (t("i 详情"), Action::Key('i')),
                (t("[ 上移"), Action::Key('[')),
                (t("] 下移"), Action::Key(']')),
            ],
            Page::Profiles => vec![
                (t("a 新建"), Action::Key('a')),
                (t("e 编辑"), Action::Key('e')),
                (t("d 删除"), Action::Key('d')),
                (t("[ 上移"), Action::Key('[')),
                (t("] 下移"), Action::Key(']')),
            ],
            Page::Connections => vec![
                (t("Enter 详情"), Action::Activate),
                (t("d 关闭"), Action::Key('d')),
                (t("D 全部关闭"), Action::Key('D')),
                (t("s 排序"), Action::Key('s')),
            ],
            Page::Rules if app.sub == 0 => vec![
                (t("Enter 启停"), Action::Activate),
                (t("a 新建"), Action::Key('a')),
                (t("e 编辑"), Action::Key('e')),
                (t("d 删除"), Action::Key('d')),
                (t("r 刷新"), Action::Key('r')),
            ],
            Page::Rules => vec![
                (t("Enter 详情"), Action::Activate),
                (t("r 更新集合"), Action::Key('r')),
            ],
            Page::Logs => vec![
                (
                    if app.paused {
                        t("p 继续")
                    } else {
                        t("p 暂停")
                    },
                    Action::Key('p'),
                ),
                (t("c 清空"), Action::Key('c')),
                (t("x 导出"), Action::Key('x')),
                (t("Enter 详情"), Action::Activate),
            ],
            Page::Settings => vec![
                (t("Enter 打开"), Action::Activate),
                (t("u 更新"), Action::Key('u')),
                ("g Geo", Action::Key('g')),
                (t("o 打开"), Action::Key('o')),
                (t("x 导出"), Action::Key('x')),
            ],
            Page::Unlock => vec![
                (t("r 检测全部"), Action::Key('r')),
                (t("Enter 单项检测"), Action::Activate),
            ],
            _ => vec![],
        };
    }
    match app.page {
        Page::Proxies => vec![
            (t("Enter 选择"), Action::Activate),
            (t("r 测速"), Action::Key('r')),
            (t("s 排序"), Action::Key('s')),
            (t("m 模式"), Action::Key('m')),
        ],
        Page::Profiles => {
            let mut b = vec![
                (
                    if app.sub == 0 {
                        t("a 链接导入")
                    } else {
                        t("a 新建")
                    },
                    Action::Key('a'),
                ),
                (t("e 编辑"), Action::Key('e')),
                (t("d 删除"), Action::Key('d')),
            ];
            if app.sub == 0 {
                b.extend([
                    (t("r 更新"), Action::Key('r')),
                    ("v YAML", Action::Key('v')),
                ]);
            }
            b.extend([
                (t("[ 上移"), Action::Key('[')),
                (t("] 下移"), Action::Key(']')),
            ]);
            b
        }
        Page::Connections => vec![
            (t("Enter 详情"), Action::Activate),
            (t("d 关闭"), Action::Key('d')),
            (t("D 全部关闭"), Action::Key('D')),
            (t("s 排序"), Action::Key('s')),
            (t("r 重载"), Action::Key('r')),
        ],
        Page::Rules if app.sub == 0 => vec![
            (t("Enter 开关"), Action::Activate),
            (t("a 新建"), Action::Key('a')),
            (t("e 编辑"), Action::Key('e')),
            (t("d 删除"), Action::Key('d')),
        ],
        Page::Rules => vec![
            (t("Enter 详情"), Action::Activate),
            (t("r 更新集合"), Action::Key('r')),
        ],
        Page::Logs => vec![
            (
                if app.paused {
                    t("p 继续")
                } else {
                    t("p 暂停")
                },
                Action::Key('p'),
            ),
            (t("c 清空"), Action::Key('c')),
            (t("Enter 详情"), Action::Activate),
        ],
        Page::Unlock => vec![
            (t("r 检测全部"), Action::Key('r')),
            (t("Enter 检测选中"), Action::Activate),
        ],
        Page::Settings => vec![
            (t("Enter 打开"), Action::Activate),
            (t("b 备份"), Action::Key('b')),
            (t("R 恢复"), Action::Key('R')),
            (t("r 版本"), Action::Key('r')),
        ],
        _ => vec![],
    }
}

fn latency_color(s: &str, p: Palette) -> Color {
    if let Some(num) = s.strip_suffix(" ms") {
        if let Ok(ms) = num.trim().parse::<u32>() {
            return if ms < 100 {
                p.green
            } else if ms < 300 {
                p.yellow
            } else {
                p.red
            };
        }
    }
    if s.contains(t("超时")) || s.contains("Timeout") {
        p.red
    } else {
        p.muted
    }
}

fn cell_style(app: &App, orig_col: usize, s: &str, p: Palette) -> Style {
    if s == "[✓]" || s == t("[✓] 当前") || s == t("开启") {
        return Style::default().fg(p.green).bold();
    }
    if s == "[ ]" || s == t("关闭") {
        return Style::default().fg(p.muted);
    }
    match app.page {
        Page::Proxies => match orig_col {
            1 => Style::default().fg(p.text),
            4 => Style::default().fg(latency_color(s, p)),
            _ => Style::default().fg(p.muted),
        },
        Page::Profiles => match orig_col {
            1 => Style::default().fg(p.text),
            _ => Style::default().fg(p.muted),
        },
        Page::Connections => match orig_col {
            0 => Style::default().fg(p.text),
            4 => Style::default().fg(p.green),
            5 => Style::default().fg(p.cyan),
            _ => Style::default().fg(p.muted),
        },
        Page::Rules if app.sub == 0 => match orig_col {
            2 => Style::default().fg(p.text),
            3 => {
                if s == "DIRECT" {
                    Style::default().fg(p.green)
                } else if s.starts_with("REJECT") {
                    Style::default().fg(p.red)
                } else {
                    Style::default().fg(p.accent)
                }
            }
            _ => Style::default().fg(p.muted),
        },
        Page::Rules => match orig_col {
            0 => Style::default().fg(p.text),
            _ => Style::default().fg(p.muted),
        },
        Page::Logs => match orig_col {
            1 => match s {
                "ERROR" => Style::default().fg(p.red).bold(),
                "WARN" | "WARNING" => Style::default().fg(p.yellow).bold(),
                "INFO" => Style::default().fg(p.cyan),
                _ => Style::default().fg(p.muted),
            },
            2 => Style::default().fg(p.text),
            _ => Style::default().fg(p.muted),
        },
        Page::Unlock => match orig_col {
            0 => Style::default().fg(p.text),
            2 => {
                if s.contains(t("不可用"))
                    || s.contains(t("受限"))
                    || s.contains(t("失败"))
                    || s.contains("Unavailable")
                    || s.contains("Blocked")
                {
                    Style::default().fg(p.red)
                } else if s.contains(t("超时"))
                    || s.contains(t("不确定"))
                    || s.contains("Timeout")
                    || s.contains("Uncertain")
                {
                    Style::default().fg(p.yellow)
                } else if s.contains(t("可用")) || s.contains(t("解锁")) || s.contains("Available")
                {
                    Style::default().fg(p.green)
                } else {
                    Style::default().fg(p.muted)
                }
            }
            _ => Style::default().fg(p.muted),
        },
        Page::Settings => match orig_col {
            0 => Style::default().fg(p.text),
            2 => Style::default().fg(p.accent),
            _ => Style::default().fg(p.muted),
        },
        _ => Style::default().fg(if orig_col == 0 { p.text } else { p.muted }),
    }
}

fn page_summary_pending<'a>(app: &App, pending: &'a crate::live::PendingView) -> Option<&'a str> {
    let matches_page = match app.page {
        Page::Proxies => {
            app.state
                .groups
                .get(app.sub)
                .is_some_and(|g| app.is_group_busy(&g.name))
                || matches!(
                    pending.kind,
                    PendingKind::SelectNode | PendingKind::SwitchMode
                )
        }
        Page::Profiles => matches!(
            pending.kind,
            PendingKind::SwitchProfile
                | PendingKind::RefreshProfile
                | PendingKind::ApplyProfile
                | PendingKind::DeleteProfile
                | PendingKind::ApplyEnhancement
                | PendingKind::ReloadCore
        ),
        Page::Connections => matches!(
            pending.kind,
            PendingKind::CloseConnection | PendingKind::CloseAllConnections
        ),
        Page::Rules => matches!(
            pending.kind,
            PendingKind::ToggleRule
                | PendingKind::EditRule
                | PendingKind::ResetRules
                | PendingKind::UpdateProvider
        ),
        Page::Unlock => pending.kind == PendingKind::UnlockDetect,
        Page::Settings => matches!(
            pending.kind,
            PendingKind::SystemProxy
                | PendingKind::TunConfig
                | PendingKind::TunService
                | PendingKind::ApplySettings
                | PendingKind::UpdateGeo
                | PendingKind::UpdateUi
                | PendingKind::UpgradeCore
                | PendingKind::Backup
                | PendingKind::RestartCore
        ),
        _ => false,
    };
    matches_page.then_some(pending.summary.as_str())
}

fn page(f: &mut Frame, app: &mut App, r: Rect, p: Palette) {
    let has_tabs = !app.tabs().is_empty();
    let tight = r.width < 48 || r.height < 12;
    let detail_rows = if tight {
        if r.height >= 14 {
            2
        } else {
            0
        }
    } else if r.height >= 23 {
        3
    } else {
        2
    };
    let parts = Layout::vertical([
        Constraint::Length(if has_tabs {
            if tight {
                1
            } else {
                2
            }
        } else {
            1
        }),
        Constraint::Length(if tight { 1 } else { 3 }),
        Constraint::Length(1),
        Constraint::Min(if tight { 1 } else { 3 }),
        Constraint::Length(detail_rows),
    ])
    .split(r);

    if has_tabs {
        let tabs = app.tabs();
        let tab_y = parts[0].y + u16::from(!tight);
        let mut start = 0;
        while start < app.sub
            && tabs[start..=app.sub]
                .iter()
                .map(|s| s.width() + 5)
                .sum::<usize>()
                > parts[0].width.saturating_sub(2) as usize
        {
            start += 1;
        }
        let mut x = parts[0].x;
        if start > 0 && parts[0].width >= 4 {
            text(f, Rect::new(x, tab_y, 2, 1), "‹ ", p.muted);
            x += 2;
        }
        let mut overflow_right = false;
        let max_right = parts[0].right().saturating_sub(2);
        for (i, label) in tabs.iter().enumerate().skip(start) {
            let w = (label.width() + 4) as u16;
            let limit = if i + 1 < tabs.len() {
                max_right
            } else {
                parts[0].right()
            };
            if x + w > limit {
                overflow_right = true;
                break;
            }
            let rect = Rect::new(x, tab_y, w, 1);
            tab_button(
                f,
                app,
                rect,
                &format!(" {label} "),
                Action::Sub(i),
                p,
                i == app.sub,
            );
            x += w + 1;
        }
        if overflow_right && parts[0].width >= 2 {
            text(
                f,
                Rect::new(parts[0].right().saturating_sub(1), tab_y, 1, 1),
                "›",
                p.muted,
            );
        }
    }

    let summary = match app.page {
        Page::Proxies => app
            .state
            .groups
            .get(app.sub)
            .map(|g| {
                let current = app
                    .live
                    .as_ref()
                    .map(|live| live.display_target(&g.selected))
                    .unwrap_or_else(|| g.selected.clone());
                locale::format(
                    "{} / {}  当前：{}  模式：{}",
                    &[
                        g.name.to_string(),
                        g.kind.to_string(),
                        current,
                        [t("规则"), t("全局"), t("直连")][app.state.mode].to_string(),
                    ],
                )
            })
            .unwrap_or(t("等待内核策略组数据").into()),
        Page::Profiles if app.sub == 0 => locale::format(
            "{} 份订阅    当前：{}",
            &[
                format!("{}", app.state.profiles.len()),
                app.active_profile_name(),
            ],
        ),
        Page::Profiles => t("增强链按列表顺序应用 · Enter 开关 · [ / ] 调整顺序").into(),
        Page::Connections => locale::format(
            "{} 个活动会话    示例流量  ↓ 223.1 MiB   ↑ 2.2 MiB",
            &[format!("{}", app.state.connections.len())],
        ),
        Page::Rules => t("规则按顺序匹配 · 第一条命中生效 · 当前为演示规则").into(),
        Page::Logs => locale::format(
            "{} 条记录    {}    最多保留 300 条演示日志",
            &[
                format!("{}", app.state.logs.len()),
                (if app.paused {
                    t("已暂停").to_string()
                } else {
                    t("持续采样").to_string()
                }),
            ],
        ),
        Page::Unlock => t("示例出口：日本 / 美国 · 检测结果仅用于展示界面").into(),
        Page::Settings => locale::format(
            "{}设置    所有表单支持本地保存    {} 份演示备份",
            &[
                app.tabs()[app.sub].to_string(),
                format!("{}", app.state.backups.len()),
            ],
        ),
        _ => String::new(),
    };
    let summary = if let Some(live) = &app.live {
        match app.page {
            Page::Connections => locale::format(
                "{} 个活动会话    累计 ↓ {}   ↑ {}",
                &[
                    format!("{}", app.state.connections.len()),
                    crate::live::bytes(live.downloaded),
                    crate::live::bytes(live.uploaded),
                ],
            ),
            Page::Rules => t("规则来自 mihomo；启停为运行时操作").into(),
            Page::Logs => locale::format(
                "{} 条日志 · {} · UTC 时间",
                &[
                    format!("{}", app.state.logs.len()),
                    if app.paused {
                        t("已暂停").to_string()
                    } else {
                        tr(&live.log_status)
                    },
                ],
            ),
            Page::Settings => t("真实模式 · 设置与工作区、内核、系统代理和备份联动").into(),
            Page::Unlock => t("真实网页可达性检测 · 出口地区参考 · 不确定结果单独标记").into(),
            Page::Profiles if app.sub == 1 => {
                t("按顺序应用 YAML / JavaScript；失败保留原配置").into()
            }
            _ => summary,
        }
    } else {
        summary
    };

    let pending = app.pending_view();
    let summary_line = if let Some(ref pv) = pending {
        if let Some(op_summary) = page_summary_pending(app, pv) {
            let elapsed = if pv.elapsed_text.is_empty() {
                String::new()
            } else {
                format!(" ({})", pv.elapsed_text)
            };
            Line::from(vec![
                Span::styled(
                    format!("{} {op_summary}{elapsed}", pv.spinner),
                    Style::default().fg(p.cyan).bold(),
                ),
                Span::styled(format!("   ·   {summary}"), Style::default().fg(p.muted)),
            ])
        } else {
            Line::from(Span::styled(summary, Style::default().fg(p.accent)))
        }
    } else {
        Line::from(Span::styled(summary, Style::default().fg(p.accent)))
    };
    if tight {
        text(f, parts[1], summary_line, p.accent);
    } else {
        let mut summary_block = block("", p);
        if pending
            .as_ref()
            .and_then(|pv| page_summary_pending(app, pv))
            .is_some()
        {
            summary_block = summary_block.border_style(Style::default().fg(p.cyan));
        }
        f.render_widget(Paragraph::new(summary_line).block(summary_block), parts[1]);
    }

    let mut x = parts[2].x;
    for (label, action) in toolbar(app) {
        let w = label.width() as u16 + 2;
        if x + w > parts[2].right() {
            break;
        }
        toolbar_button(f, app, Rect::new(x, parts[2].y, w, 1), label, action, p);
        x += w + 1;
    }

    let rows = app.rows();
    let count = rows.len();
    let title = if app.searching || !app.query.is_empty() {
        locale::format(
            "搜索 / {}{}  · {} 项",
            &[
                app.query.to_string(),
                (if app.searching { "▏" } else { "" }).to_string(),
                format!("{count}"),
            ],
        )
    } else {
        locale::format(
            "{}  · {} 项    / 搜索",
            &[app.page.localized_title(app.language), format!("{count}")],
        )
    };
    let (headers, mut widths, indices) = column_plan(app, parts[3].width);
    for (header, width) in headers.iter().zip(&mut widths) {
        if let Constraint::Length(length) = width {
            *length = (*length).max(header.width() as u16);
        }
    }
    let active_group_name = if app.page == Page::Proxies {
        app.state.groups.get(app.sub).map(|g| g.name.as_str())
    } else {
        None
    };
    let spinner = app.spinner_frame();
    let table_rows: Vec<Row> = rows
        .iter()
        .map(|r| {
            let row_busy = match app.page {
                Page::Proxies => active_group_name
                    .zip(app.state.nodes.get(r.id))
                    .is_some_and(|(group, node)| app.is_node_switching(group, &node.name)),
                Page::Profiles if app.sub == 0 => app.is_profile_busy(r.id),
                Page::Rules if app.sub == 0 => app.is_rule_busy(r.id),
                Page::Rules => r
                    .cells
                    .first()
                    .is_some_and(|name| app.is_provider_busy(name)),
                _ => false,
            };
            let busy_col = match app.page {
                Page::Proxies | Page::Profiles => 1,
                Page::Rules if app.sub == 0 => 2,
                Page::Rules => 0,
                _ => usize::MAX,
            };
            Row::new(indices.iter().filter_map(|&orig_col| {
                let s = r.cells.get(orig_col)?;
                if row_busy && orig_col == busy_col {
                    Some(
                        Cell::from(format!("{spinner} {s}"))
                            .style(Style::default().fg(p.cyan).bold()),
                    )
                } else {
                    Some(Cell::from(s.clone()).style(cell_style(app, orig_col, s, p)))
                }
            }))
            .height(1)
            .bottom_margin(0)
        })
        .collect();
    let table = Table::new(table_rows, widths)
        .header(
            Row::new(headers)
                .height(1)
                .bottom_margin(0)
                .style(Style::default().fg(p.text).bold()),
        )
        .block(block(title, p))
        .column_spacing(2)
        .row_highlight_style(Style::default().bg(p.raised).fg(p.accent).bold())
        .highlight_symbol("› ");
    let mut state = TableState::default()
        .with_offset(app.table_offset)
        .with_selected(if count > 0 {
            Some(app.selected.min(count - 1))
        } else {
            None
        });
    f.render_stateful_widget(table, parts[3], &mut state);
    app.table_offset = state.offset();
    let inner = inset(parts[3], 1, 1);
    if count == 0 {
        text(
            f,
            Rect::new(inner.x + 2, inner.y + 1, inner.width.saturating_sub(4), 1),
            if app.live.is_some() && app.query.is_empty() {
                t("暂无真实数据 · 连接或功能状态见上方说明")
            } else if app.query.is_empty() {
                t("暂无条目 · 使用上方操作添加或重新载入")
            } else {
                t("没有匹配结果 · Esc 清除筛选")
            },
            p.muted,
        );
    }
    for i in 0..inner.height.saturating_sub(1) {
        let index = state.offset() + i as usize;
        if index >= count {
            break;
        }
        let rect = Rect::new(inner.x, inner.y + 1 + i, inner.width, 1);
        if rect.y < inner.bottom() {
            app.hits.push((rect, Action::Select(index)));
        }
    }
    let detail = rows
        .get(app.selected)
        .map(|r| match app.page {
            Page::Proxies => {
                let base = locale::format(
                    "{} · {} · {}    Enter 选用此节点",
                    &[
                        r.cells[1].to_string(),
                        r.cells[2].to_string(),
                        r.cells[3].to_string(),
                    ],
                );
                if let Some(candidates) = app.live.as_ref().and_then(|live| {
                    let node = app.state.nodes.get(r.id)?;
                    let meta = live.group_meta.get(&node.name)?;
                    if meta.all.is_empty() {
                        return None;
                    }
                    let delays: HashMap<&str, Option<u16>> = app
                        .state
                        .nodes
                        .iter()
                        .map(|n| (n.name.as_str(), n.delay))
                        .collect();
                    let items: Vec<String> = meta
                        .all
                        .iter()
                        .map(|member| {
                            let delay = delays
                                .get(member.as_str())
                                .copied()
                                .flatten()
                                .map(|d| format!("{d} ms"))
                                .unwrap_or_else(|| "—".into());
                            if meta.selected == *member {
                                format!("[✓] {member} {delay}")
                            } else {
                                format!("{member} {delay}")
                            }
                        })
                        .collect();
                    Some(locale::format("优选候选：{}", &[items.join(" · ")]))
                }) {
                    format!("{base}\n{candidates}")
                } else {
                    base
                }
            }
            Page::Profiles if app.sub == 0 => {
                let pr = &app.state.profiles[r.id];
                locale::format(
                    "{}\n{} · Enter 设为当前订阅",
                    &[pr.name.to_string(), redact_url(&pr.url)],
                )
            }
            Page::Profiles => format!(
                "{}\n{}",
                r.cells[1],
                if app.live.is_some() {
                    t("配置内容使用 e 编辑；按顺序执行并通过内核校验。")
                } else {
                    t("演示模式只保存内容，不执行配置增强。")
                }
            ),
            Page::Settings => format!("{}\n{}", r.cells[0], r.cells[1]),
            _ => r.cells.join("   ·   "),
        })
        .unwrap_or_else(|| t("使用 / 搜索，Esc 清除筛选。").into());
    if detail_rows > 0 {
        f.render_widget(
            Paragraph::new(detail)
                .style(Style::default().fg(p.muted))
                .wrap(Wrap { trim: false })
                .block(Block::default().padding(Padding::new(1, 1, u16::from(detail_rows > 2), 0))),
            parts[4],
        );
    }
}

fn column_plan(app: &App, width: u16) -> (Vec<&'static str>, Vec<Constraint>, Vec<usize>) {
    use Constraint::*;
    let narrow = width < 56;
    match app.page {
        Page::Proxies if narrow => (
            vec![t("状态"), t("节点名称"), t("延迟")],
            vec![Length(4), Min(10), Length(8)],
            vec![0, 1, 4],
        ),
        Page::Proxies => (
            vec![t("状态"), t("节点名称"), t("协议"), t("地区"), t("延迟")],
            vec![Length(4), Min(14), Length(12), Length(4), Length(8)],
            vec![0, 1, 2, 3, 4],
        ),
        Page::Profiles if app.sub == 0 && narrow => (
            vec![t("状态"), t("订阅名称"), t("用量")],
            vec![Length(8), Min(10), Length(10)],
            vec![0, 1, 2],
        ),
        Page::Profiles if app.sub == 0 => (
            vec![
                t("状态"),
                t("订阅名称"),
                t("用量"),
                t("更新间隔"),
                t("最近更新"),
            ],
            vec![Length(8), Min(12), Length(13), Length(9), Length(20)],
            vec![0, 1, 2, 3, 4],
        ),
        Page::Profiles if narrow => (
            vec![t("顺序"), t("名称"), t("状态")],
            vec![Length(3), Min(10), Length(6)],
            vec![0, 1, 3],
        ),
        Page::Profiles => (
            vec![t("顺序"), t("名称"), t("类型"), t("状态")],
            vec![Length(5), Min(15), Length(12), Length(6)],
            vec![0, 1, 2, 3],
        ),
        Page::Connections if narrow => (
            vec![t("目标地址"), t("下载"), t("上传")],
            vec![Min(12), Length(9), Length(8)],
            vec![0, 4, 5],
        ),
        Page::Connections => (
            vec![
                t("目标地址"),
                t("进程"),
                t("网络"),
                t("出站链"),
                t("下载"),
                t("上传"),
            ],
            vec![
                Min(16),
                Length(8),
                Length(5),
                Percentage(23),
                Length(10),
                Length(9),
            ],
            vec![0, 1, 2, 3, 4, 5],
        ),
        Page::Rules if app.sub == 0 && narrow => (
            vec![t("状态"), t("匹配内容"), t("出站策略")],
            vec![Length(4), Min(10), Length(10)],
            vec![0, 2, 3],
        ),
        Page::Rules if app.sub == 0 => (
            vec![t("状态"), t("类型"), t("匹配内容"), t("出站策略")],
            vec![Length(4), Length(16), Min(15), Length(12)],
            vec![0, 1, 2, 3],
        ),
        Page::Rules if narrow => (
            vec![t("集合名称"), t("规则数"), t("状态")],
            vec![Min(10), Length(7), Length(8)],
            vec![0, 2, 4],
        ),
        Page::Rules => (
            if app.live.is_some() {
                vec![t("集合名称"), t("行为"), t("规则数"), t("来源"), t("更新")]
            } else {
                vec![t("集合名称"), t("行为"), t("规则数"), t("策略"), t("状态")]
            },
            vec![Min(12), Length(18), Length(8), Length(8), Length(10)],
            vec![0, 1, 2, 3, 4],
        ),
        Page::Logs if narrow => (
            vec![t("时间"), t("内容")],
            vec![Length(8), Min(10)],
            vec![0, 2],
        ),
        Page::Logs => (
            vec![t("时间"), t("等级"), t("内容")],
            vec![Length(8), Length(6), Min(18)],
            vec![0, 1, 2],
        ),
        Page::Unlock if narrow => (
            vec![t("服务"), t("结果")],
            vec![Min(10), Length(14)],
            vec![0, 2],
        ),
        Page::Unlock => (
            vec![t("服务"), t("类型"), t("结果"), t("区域")],
            vec![Min(20), Length(10), Length(18), Length(5)],
            vec![0, 1, 2, 3],
        ),
        _ if narrow => (
            vec![t("设置项"), t("说明")],
            vec![Length(16), Min(8)],
            vec![0, 1],
        ),
        _ => (
            vec![t("设置项"), t("说明"), ""],
            vec![
                Length(if width >= 78 { 28 } else { 20 }),
                Min(14),
                Length(2),
            ],
            vec![0, 1, 2],
        ),
    }
}

fn redact_url(url: &str) -> String {
    let base = url.split('?').next().unwrap_or(url);
    let Some((scheme, rest)) = base.split_once("://") else {
        return t("本地配置").into();
    };
    let host = rest
        .split('/')
        .next()
        .unwrap_or("")
        .rsplit('@')
        .next()
        .unwrap_or("");
    format!("{scheme}://{host}/…")
}

fn modal(f: &mut Frame, app: &mut App, area: Rect, p: Palette) {
    if area.width < 24 || area.height < 8 {
        return;
    }
    let current = app.modal.clone().unwrap();
    let (max_w, max_h) = match &current {
        Modal::Quit { .. } => (68, 11),
        Modal::Confirm { .. } => (72, 16),
        _ => (88, 34),
    };
    let width = area
        .width
        .saturating_sub(if area.width < 48 { 4 } else { 8 })
        .min(max_w);
    let height = area
        .height
        .saturating_sub(if area.height < 20 { 2 } else { 4 })
        .min(max_h);
    let r = Rect::new(
        (area.width - width) / 2,
        (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, r);
    f.render_widget(Block::default().style(Style::default().bg(p.panel)), r);
    match current {
        Modal::Backups { selected } => {
            f.render_widget(
                block(
                    if let Some(live) = &app.live {
                        if live.backups_remote {
                            t("备份与恢复 / WebDAV")
                        } else {
                            t("备份与恢复 / 本地")
                        }
                    } else {
                        t("备份与恢复 / 本地演示")
                    },
                    p,
                )
                .border_style(Style::default().fg(p.accent))
                .title_style(Style::default().fg(p.accent).bold()),
                r,
            );
            let inner = inset(r, if r.width < 36 { 2 } else { 3 }, 2);
            text(
                f,
                line_area(inner, 0, 1),
                if app.live.is_some() {
                    t("←→ 本地 / WebDAV   u 上传选中备份   e 设置")
                } else {
                    t("本地快照    /    WebDAV 配置按 e 打开")
                },
                p.accent,
            );
            text(
                f,
                line_area(inner, 2, 1),
                t("包含设置、订阅、增强链与规则 · 最多保留 10 份"),
                p.muted,
            );
            let records: Vec<(String, String)> = if let Some(live) = &app.live {
                live.backups
                    .iter()
                    .map(|b| {
                        (
                            b.file.clone(),
                            if live.backups_remote {
                                t("远端文件").into()
                            } else if !b.valid {
                                t("文件损坏，可删除").into()
                            } else {
                                locale::format(
                                    "{} 份订阅 · {}",
                                    &[
                                        format!("{}", b.profiles),
                                        (if b.encrypted {
                                            t("已加密")
                                        } else {
                                            t("未加密")
                                        })
                                        .to_string(),
                                    ],
                                )
                            },
                        )
                    })
                    .collect()
            } else {
                app.state
                    .backups
                    .iter()
                    .map(|b| {
                        (
                            b.name.clone(),
                            locale::format(
                                "{} 份订阅 · {} 条规则",
                                &[
                                    format!("{}", b.profiles.len()),
                                    format!("{}", b.rules.len()),
                                ],
                            ),
                        )
                    })
                    .collect()
            };
            let capacity = inner.height.saturating_sub(9) as usize;
            let offset = selected.saturating_sub(capacity.saturating_sub(1));
            for (i, (name, info)) in records.iter().enumerate().skip(offset).take(capacity) {
                let rect = line_area(inner, 3 + (i - offset) as u16, 1);
                f.render_widget(
                    Paragraph::new(format!(
                        "{} {}  {}",
                        if i == selected { "›" } else { " " },
                        name,
                        info
                    ))
                    .style(
                        Style::default()
                            .fg(if i == selected { p.accent } else { p.text })
                            .bg(if i == selected { p.raised } else { p.panel })
                            .add_modifier(if i == selected {
                                Modifier::BOLD
                            } else {
                                Modifier::empty()
                            }),
                    ),
                    rect,
                );
                app.hits.push((rect, Action::BackupSelect(i)));
            }
            if records.is_empty() {
                text(
                    f,
                    line_area(inner, 5, 1),
                    t("尚无备份 · b 创建，←→ 切换本地 / WebDAV"),
                    p.muted,
                );
            }
            if app.live.is_some() {
                if let Some(pv) = app.pending_view() {
                    text(
                        f,
                        line_area(inner, inner.height.saturating_sub(5), 1),
                        format!("{} {}", pv.spinner, pv.summary),
                        p.cyan,
                    );
                } else {
                    text(
                        f,
                        line_area(inner, inner.height.saturating_sub(5), 1),
                        tr(&app.status),
                        status_color(&app.status, p),
                    );
                }
            }
            text(
                f,
                line_area(inner, inner.height.saturating_sub(3), 1),
                t("↑↓ 选择   Enter/双击 恢复   d 删除   Esc 关闭"),
                p.muted,
            );
            button(
                f,
                app,
                (Rect::new(inner.x, inner.bottom().saturating_sub(1), 18, 1)).intersection(inner),
                t("b 创建快照"),
                Action::Key('b'),
                p,
                true,
            );
            button(
                f,
                app,
                (Rect::new(inner.x + 20, inner.bottom().saturating_sub(1), 20, 1))
                    .intersection(inner),
                t("e WebDAV 设置"),
                Action::Key('e'),
                p,
                false,
            );
        }
        Modal::Form {
            title,
            fields,
            active,
            mut scroll,
            error,
            target,
        } => {
            let quick_apply = fields.len() == 1 && fields[0].key == "mixed_port";
            let tun_password = matches!(
                &target,
                SaveTarget::TunServicePassword | SaveTarget::UninstallTunServicePassword
            );
            let submit_label = if matches!(&target, SaveTarget::UninstallTunServicePassword) {
                t("Enter 卸载服务")
            } else if tun_password {
                t("Enter 安装服务")
            } else if quick_apply {
                t("s 保存并应用")
            } else {
                t("s 保存")
            };
            let submit_width = (submit_label.width() as u16 + 2).max(19);
            f.render_widget(
                block(
                    format!(
                        "{title}  /  {}",
                        if app.live.is_some() {
                            t("真实模式")
                        } else {
                            t("本地演示")
                        }
                    ),
                    p,
                )
                .border_style(Style::default().fg(p.accent))
                .title_style(Style::default().fg(p.accent).bold()),
                r,
            );
            let inner = inset(r, 2, 1);
            let field_area = Rect::new(
                inner.x,
                inner.y + 1,
                inner.width,
                inner.height.saturating_sub(5),
            );
            let h = |i: usize| {
                if matches!(fields[i].kind, Kind::Multiline) {
                    7u16.min(field_area.height)
                } else {
                    2
                }
            };
            if active < scroll {
                scroll = active;
            }
            while (scroll..=active).map(h).sum::<u16>() > field_area.height && scroll < active {
                scroll += 1;
            }
            if let Some(Modal::Form { scroll: s, .. }) = &mut app.modal {
                *s = scroll;
            }
            text(
                f,
                line_area(inner, 0, 1),
                locale::format(
                    "字段 {}/{}    Tab 切换 · Ctrl+U 清空 · {}",
                    &[
                        format!("{}", active + 1),
                        format!("{}", fields.len()),
                        submit_label.to_string(),
                    ],
                ),
                p.muted,
            );
            let importing = app.profile_import_pending.is_some();
            let import_label = if importing {
                format!("[ {} {} ]", app.spinner_frame(), t("导入中"))
            } else {
                t("[ 导入 ]").to_string()
            };
            let import_width = (import_label.width() as u16).max(t("[ 导入 ]").width() as u16);
            let mut y = field_area.y;
            for (i, field) in fields.iter().enumerate().skip(scroll) {
                let height = h(i);
                if y + height > field_area.bottom() {
                    break;
                }
                let selected = i == active && !app.form_save_focused;
                let color = if selected { p.accent } else { p.muted };
                text(
                    f,
                    Rect::new(field_area.x, y, field_area.width, 1),
                    Line::from(Span::styled(
                        format!("{} {}", if selected { "›" } else { " " }, tr(&field.label)),
                        Style::default().fg(color).add_modifier(if selected {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                    )),
                    color,
                );
                let has_import = field.key == "url" && matches!(&target, SaveTarget::Profile(_));
                let available_width = field_area.width.saturating_sub(2);
                let input = Rect::new(
                    field_area.x + 2,
                    y + 1,
                    if has_import {
                        available_width.saturating_sub(import_width + 1)
                    } else {
                        available_width
                    },
                    height.saturating_sub(1).max(1),
                );
                let rendered = match field.kind {
                    Kind::Toggle => fit_input(
                        &format!(
                            "{}  {}    ← →",
                            if field.value == "开启" {
                                "[✓]"
                            } else {
                                "[ ]"
                            },
                            locale::choice_label(&field.value)
                        ),
                        input.width as usize,
                        false,
                    ),
                    Kind::Choice(_) => fit_input(
                        &format!("‹  {}  ›", locale::choice_label(&field.value)),
                        input.width as usize,
                        false,
                    ),
                    Kind::Secret => {
                        let masked = format!(
                            "{}{}",
                            "•".repeat(field.value.chars().count()),
                            if selected { "▏" } else { "" }
                        );
                        fit_input(&masked, input.width as usize, selected)
                    }
                    Kind::Multiline => visible_multiline(
                        &field.value,
                        field.cursor,
                        input.width as usize,
                        input.height as usize,
                        selected,
                    ),
                    _ => {
                        let mut value = field.value.clone();
                        if selected {
                            let cursor = field.cursor.min(value.len());
                            value.insert(cursor, '▏');
                        }
                        fit_input(&value, input.width as usize, selected)
                    }
                };
                f.render_widget(
                    Paragraph::new(rendered).style(
                        Style::default()
                            .fg(if selected { p.text } else { p.muted })
                            .bg(if selected { p.raised } else { p.pill }),
                    ),
                    input,
                );
                app.hits.push((
                    Rect::new(field_area.x, y, input.width + 2, height),
                    Action::Field(i),
                ));
                if has_import {
                    let button_area =
                        Rect::new(input.x + input.width + 1, input.y, import_width, 1);
                    let clamped = button_area.intersection(field_area).intersection(f.area());
                    let style = if importing {
                        Style::default().fg(p.on_accent).bg(p.cyan).bold()
                    } else if selected {
                        Style::default().fg(p.on_accent).bg(p.accent).bold()
                    } else {
                        Style::default().fg(p.accent).bg(p.pill).bold()
                    };
                    f.render_widget(
                        Paragraph::new(import_label.clone()).centered().style(style),
                        clamped,
                    );
                    // Make the whole right side of the two-line field clickable, including the
                    // spacing around the visible label. The button remains the last hit target.
                    let hit_x = button_area.x.saturating_sub(1);
                    let hit_rect =
                        Rect::new(hit_x, y, field_area.right().saturating_sub(hit_x), height)
                            .intersection(f.area());
                    app.hits.push((hit_rect, Action::ImportProfile));
                }
                y += height;
            }
            let (hint, hint_style) = if importing
                && matches!(&target, SaveTarget::Profile(_))
                && (error.is_empty() || error == "正在下载并校验订阅配置…")
            {
                let elapsed = app
                    .profile_import_elapsed_text()
                    .map(|e| format!(" ({e})"))
                    .unwrap_or_default();
                (
                    format!(
                        "{} {}{}",
                        app.spinner_frame(),
                        t("正在下载并校验订阅配置…"),
                        elapsed
                    ),
                    Style::default().fg(p.cyan).bold(),
                )
            } else if !error.is_empty() {
                (tr(&error), Style::default().fg(p.red).bold())
            } else {
                let msg = if matches!(&target, SaveTarget::Profile(_)) {
                    t("订阅链接按 Enter 导入；Tab 到保存按钮后按 s 保存").into()
                } else if tun_password {
                    t("密码仅通过管道交给 sudo，不写入参数、配置或日志；Esc 取消").into()
                } else if quick_apply {
                    t("端口通过占用检查和 mihomo 校验后立即应用；Esc 取消").into()
                } else if app.live.is_some() {
                    t("网络参数发送至内核；Esc 取消未保存修改").into()
                } else {
                    t("网络设置仅保存演示值；Esc 取消未保存修改").to_string()
                };
                (msg, Style::default().fg(p.muted))
            };
            f.render_widget(
                Paragraph::new(hint).style(hint_style),
                Rect::new(inner.x, inner.bottom().saturating_sub(3), inner.width, 1)
                    .intersection(f.area()),
            );
            button(
                f,
                app,
                (Rect::new(inner.x, inner.bottom().saturating_sub(1), submit_width, 1))
                    .intersection(inner),
                submit_label,
                Action::Submit,
                p,
                app.form_save_focused,
            );
            button(
                f,
                app,
                (Rect::new(
                    inner.x + submit_width + 2,
                    inner.bottom().saturating_sub(1),
                    15,
                    1,
                ))
                .intersection(inner),
                t("Esc 取消"),
                Action::Cancel,
                p,
                false,
            );
        }
        Modal::Detail {
            title,
            body,
            scroll,
        } => {
            f.render_widget(
                block(title.clone(), p)
                    .border_style(Style::default().fg(p.accent))
                    .title_style(Style::default().fg(p.accent).bold()),
                r,
            );
            let inner = inset(r, 2, 1);
            f.render_widget(
                Paragraph::new(
                    if title.contains("配置")
                        || title.contains("YAML")
                        || title.contains("UTC")
                        || title == "规则集合"
                    {
                        body
                    } else {
                        tr(&body)
                    },
                )
                .wrap(Wrap { trim: false })
                .scroll((scroll, 0))
                .style(Style::default().fg(p.text)),
                Rect::new(
                    inner.x,
                    inner.y + 1,
                    inner.width,
                    inner.height.saturating_sub(3),
                ),
            );
            button(
                f,
                app,
                (Rect::new(inner.x, inner.bottom().saturating_sub(1), 18, 1)).intersection(inner),
                t("Esc 关闭"),
                Action::Cancel,
                p,
                true,
            );
            text(
                f,
                Rect::new(
                    inner.x + 20,
                    inner.bottom().saturating_sub(1),
                    inner.width.saturating_sub(20),
                    1,
                )
                .intersection(inner),
                t("↑ ↓ 滚动 / PgUp PgDn"),
                p.muted,
            );
        }
        Modal::Quit { selected } => {
            f.render_widget(
                block("退出", p)
                    .border_style(Style::default().fg(p.yellow))
                    .title_style(Style::default().fg(p.yellow).bold()),
                r,
            );
            let inner = inset(
                r,
                if r.width < 32 { 2 } else { 3 },
                if r.height < 11 { 1 } else { 2 },
            );
            text(
                f,
                line_area(inner, 0, 1),
                t("关闭界面后是否保持后台运行？"),
                p.text,
            );
            for (i, (label, action)) in [
                (t("后台运行"), Action::QuitBackground),
                (t("退出并停止内核"), Action::QuitStop),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    f,
                    app,
                    (line_area(inner, 2 + i as u16, 1)).intersection(inner),
                    label,
                    action,
                    p,
                    i == selected,
                );
            }
            button(
                f,
                app,
                (Rect::new(inner.x, inner.bottom().saturating_sub(1), 16, 1)).intersection(inner),
                t("Esc 取消"),
                Action::Cancel,
                p,
                false,
            );
        }
        Modal::Confirm { title, body, .. } => {
            f.render_widget(
                block(title.clone(), p)
                    .border_style(Style::default().fg(p.yellow))
                    .title_style(Style::default().fg(p.yellow).bold()),
                r,
            );
            let inner = inset(
                r,
                if r.width < 32 { 2 } else { 3 },
                if r.height < 12 { 1 } else { 2 },
            );
            text(
                f,
                line_area(inner, 0, 1),
                Line::from(Span::styled(
                    t("确认操作"),
                    Style::default().fg(p.yellow).bold(),
                )),
                p.yellow,
            );
            f.render_widget(
                Paragraph::new(tr(&body))
                    .wrap(Wrap { trim: false })
                    .style(Style::default().fg(p.text)),
                Rect::new(
                    inner.x,
                    inner.y + 2,
                    inner.width,
                    inner.height.saturating_sub(4),
                ),
            );
            button(
                f,
                app,
                (Rect::new(inner.x, inner.bottom().saturating_sub(1), 18, 1)).intersection(inner),
                t("Enter 确认"),
                Action::Submit,
                p,
                true,
            );
            button(
                f,
                app,
                (Rect::new(inner.x + 20, inner.bottom().saturating_sub(1), 16, 1))
                    .intersection(inner),
                t("Esc 取消"),
                Action::Cancel,
                p,
                false,
            );
        }
        Modal::Palette { query, selected } => {
            f.render_widget(
                block(t("页面跳转"), p)
                    .border_style(Style::default().fg(p.accent))
                    .title_style(Style::default().fg(p.accent).bold()),
                r,
            );
            let inner = inset(r, if r.width < 32 { 2 } else { 3 }, 2);
            text(
                f,
                line_area(inner, 0, 1),
                locale::format("搜索页面  / {query}▏", std::slice::from_ref(&query)),
                p.accent,
            );
            let entries = app.localized_palette_entries(&query);
            for (i, page) in entries.iter().enumerate() {
                let rect = line_area(inner, 2 + i as u16, 1);
                if rect.height == 0 || rect.y >= inner.bottom().saturating_sub(2) {
                    break;
                }
                button(
                    f,
                    app,
                    (rect).intersection(inner),
                    &format!(
                        "{}   {} / {}",
                        page.index() + 1,
                        page.localized_title(app.language),
                        page.slug()
                    ),
                    Action::Page(*page),
                    p,
                    i == selected,
                );
            }
            if entries.is_empty() {
                text(f, line_area(inner, 4, 1), t("没有匹配页面"), p.muted);
            }
            button(
                f,
                app,
                (Rect::new(inner.x, inner.bottom().saturating_sub(1), 16, 1)).intersection(inner),
                t("Esc 关闭"),
                Action::Cancel,
                p,
                false,
            );
        }
    }
}

fn visible_multiline(
    value: &str,
    cursor: usize,
    width: usize,
    height: usize,
    selected: bool,
) -> String {
    if height == 0 || width == 0 {
        return String::new();
    }
    let cursor = cursor.min(value.len());
    let before_cursor = &value[..cursor];
    let cursor_line = before_cursor.bytes().filter(|&b| b == b'\n').count();
    let cursor_col = before_cursor
        .rfind('\n')
        .map(|pos| cursor - (pos + 1))
        .unwrap_or(cursor);
    let offset = if selected {
        cursor_line.saturating_sub(height.saturating_sub(1))
    } else {
        0
    };
    value
        .split('\n')
        .enumerate()
        .skip(offset)
        .take(height)
        .map(|(line_idx, line)| {
            if selected && line_idx == cursor_line {
                let mut with_cursor = String::with_capacity(line.len() + '▏'.len_utf8());
                let split = cursor_col.min(line.len());
                with_cursor.push_str(&line[..split]);
                with_cursor.push('▏');
                with_cursor.push_str(&line[split..]);
                fit_input(&with_cursor, width, true)
            } else {
                fit_input(line, width, false)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn fit_input(value: &str, width: usize, focused: bool) -> String {
    if width == 0 {
        return String::new();
    }
    if value.width() <= width {
        return value.into();
    }
    let chars: Vec<char> = value.chars().collect();
    let char_widths: Vec<usize> = chars.iter().map(|c| c.width().unwrap_or(0)).collect();
    let cursor = if focused {
        chars
            .iter()
            .position(|c| *c == '▏')
            .unwrap_or(chars.len().saturating_sub(1))
    } else {
        0
    };
    let mut start = 0;
    if focused {
        let mut span_width: usize = char_widths[..=cursor].iter().sum();
        let budget = width.saturating_sub(1);
        while span_width > budget && start < cursor {
            span_width = span_width.saturating_sub(char_widths[start]);
            start += 1;
        }
    }
    let mut out = String::with_capacity(width * 3);
    let mut used = 0;
    if start > 0 {
        out.push('‹');
        used = 1;
    }
    for (c, cw) in chars.into_iter().zip(char_widths).skip(start) {
        if used + cw > width {
            break;
        }
        out.push(c);
        used += cw;
    }
    out
}

#[cfg(test)]
mod traffic_tests {
    use super::TRAFFIC_GRAPH_MAX;

    #[test]
    fn traffic_scale_is_fixed_for_small_and_large_rates() {
        assert_eq!(TRAFFIC_GRAPH_MAX, 100 * 1024 * 1024);
    }
}
