#[path = "support/fixtures.rs"]
mod fixtures;
use clash_verge_tui::{
    app::{Action, App, Field, Modal, SaveTarget},
    core::{Command, CoreEvent, Snapshot},
    live::{LiveState, ManagedSettings},
    model::*,
    settings::Kind,
    subscriptions::FetchedProfile,
    ui,
};
use ratatui::{backend::TestBackend, Terminal};
use serde_json::json;
fn snapshot() -> Snapshot {
    Snapshot {
        version: "fixture".into(),
        config: fixtures::response("/configs"),
        proxies: fixtures::response("/proxies"),
        rules: fixtures::response("/rules"),
        providers: fixtures::response("/providers/rules"),
        connections: fixtures::response("/connections"),
    }
}
fn app() -> App {
    let mut app = App::new(DemoState::default(), "/tmp/fixture".into());
    app.state.settings.insert("language".into(), "zh-CN".into());
    app.sync_language();
    app.live = Some(LiveState::new("http://localhost".into(), vec![], None));
    app.handle_core(CoreEvent::Snapshot(Box::new(snapshot())));
    app
}
#[test]
fn live_group_membership_and_pending_operations_never_simulate_success() {
    let mut a = app();
    a.navigate(Page::Proxies);
    a.sub = a
        .state
        .groups
        .iter()
        .position(|g| g.name == "Main / #?")
        .unwrap();
    let rows = a.rows();
    assert_eq!(rows.len(), 2);
    assert!(rows
        .iter()
        .all(|r| ["First", "Second"].contains(&a.state.nodes[r.id].name.as_str())));
    a.selected = 1;
    a.activate();
    assert!(
        matches!(&a.live.as_ref().unwrap().outbox[0],Command::Select{node,..} if node=="Second")
    );
    assert_eq!(a.state.groups[a.sub].selected, "First");
    a.handle_core(CoreEvent::Completed(Err("HTTP 500".into())));
    assert!(!a.live.as_ref().unwrap().pending);
    assert_eq!(a.state.groups[a.sub].selected, "First");
    a.handle_core(CoreEvent::Offline("down".into()));
    let count = a.live.as_ref().unwrap().outbox.len();
    a.activate();
    assert_eq!(a.live.as_ref().unwrap().outbox.len(), count);
    a.handle_core(CoreEvent::Snapshot(Box::new(snapshot())));
    assert!(a.live.as_ref().unwrap().connected);
    a.sub = a
        .state
        .groups
        .iter()
        .position(|g| g.name == "AUTO")
        .unwrap();
    a.selected = 0;
    a.activate();
    assert!(
        matches!(a.live.as_ref().unwrap().outbox.last(),Some(Command::Select{group,..}) if group=="AUTO")
    );
}
#[test]
fn real_rule_index_and_connection_uuid_are_used_after_confirmation() {
    let mut a = app();
    a.navigate(Page::Rules);
    a.activate();
    assert!(matches!(
        a.live.as_ref().unwrap().outbox[0],
        Command::DisableRule {
            index: 7,
            disabled: true
        }
    ));
    a.handle_core(CoreEvent::Completed(Ok(())));
    a.live.as_mut().unwrap().outbox.clear();
    a.navigate(Page::Connections);
    a.command('d');
    a.key(crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Enter,
        crossterm::event::KeyModifiers::NONE,
    ));
    assert!(
        matches!(&a.live.as_ref().unwrap().outbox[0],Command::Close(Some(id)) if id=="uuid-connection")
    );
}
#[test]
fn live_startup_empty_groups_and_disconnect_render_without_demo_fixtures() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = App::new_live(
        dir.path().into(),
        "http://127.0.0.1:9090".into(),
        vec![],
        0,
        None,
    )
    .unwrap();
    for page in Page::ALL {
        a.navigate(page);
        let mut terminal = Terminal::new(TestBackend::new(76, 24)).unwrap();
        terminal.draw(|f| ui::draw(f, &mut a)).unwrap();
        assert!(a.state.nodes.is_empty());
        assert!(a.state.connections.is_empty());
        assert!(a.state.logs.is_empty());
    }
    a.handle_core(CoreEvent::Snapshot(Box::new(snapshot())));
    a.handle_core(CoreEvent::Offline("offline".into()));
    assert!(a.live.as_ref().unwrap().down_rate.is_none());
    a.navigate(Page::Proxies);
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    terminal.draw(|f| ui::draw(f, &mut a)).unwrap();
}
#[test]
fn live_preferences_do_not_persist_core_config_credentials_or_connections() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = App::new_live(
        dir.path().into(),
        "http://localhost".into(),
        vec![],
        0,
        None,
    )
    .unwrap();
    a.handle_core(CoreEvent::Snapshot(Box::new(snapshot())));
    a.state
        .settings
        .insert("secret".into(), "DO-NOT-SAVE".into());
    a.state.settings.insert("theme".into(), "浅色".into());
    a.save_preferences().unwrap();
    let text = std::fs::read_to_string(dir.path().join("live-preferences.json")).unwrap();
    assert!(!text.contains("DO-NOT-SAVE"));
    assert!(!text.contains("example.com"));
    assert!(!dir.path().join("demo-state.json").exists());
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["theme"], json!("浅色"));
}

#[test]
fn busy_workspace_preserves_unsaved_form_input() {
    let mut a = app();
    a.navigate(Page::Settings);
    a.sub = 1;
    a.activate();
    let fields = if let Some(clash_verge_tui::app::Modal::Form { fields, .. }) = &a.modal {
        fields.clone()
    } else {
        panic!("expected form")
    };
    a.live.as_mut().unwrap().pending = true;
    a.save_live_form(&fields, &clash_verge_tui::app::SaveTarget::Settings(0));
    assert!(
        matches!(&a.modal,Some(clash_verge_tui::app::Modal::Form{error,..}) if error.contains("保存按钮"))
    );
}

#[test]
fn profile_link_import_keeps_the_form_open_and_fills_the_yaml_editor() {
    let mut app = app();
    app.form(
        "订阅配置",
        vec![
            Field::new("name", "名称", "", Kind::Text),
            Field::new("proxy", "下载代理", "", Kind::Text),
            Field::new(
                "url",
                "订阅文件链接（可直接导入）",
                "  https://example.com/profile.yaml  ",
                Kind::Text,
            ),
            Field::new("content", "订阅配置 YAML", "", Kind::Multiline),
        ],
        SaveTarget::Profile(None),
    );
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    terminal.draw(|frame| ui::draw(frame, &mut app)).unwrap();
    let import_area = app
        .hits
        .iter()
        .find_map(|(area, action)| matches!(action, Action::ImportProfile).then_some(*area))
        .expect("import button hit area");
    app.mouse(crossterm::event::MouseEvent {
        kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
        column: import_area.x + import_area.width / 2,
        row: import_area.y,
        modifiers: crossterm::event::KeyModifiers::NONE,
    });
    let request = match app.live.as_ref().unwrap().outbox.last().unwrap() {
        Command::ImportProfile {
            request,
            url,
            proxy,
        } => {
            assert_eq!(url, "https://example.com/profile.yaml");
            assert!(proxy.is_none());
            *request
        }
        command => panic!("unexpected command: {command:?}"),
    };
    assert!(!app.live.as_ref().unwrap().pending);
    app.handle_core(CoreEvent::ProfileImported {
        request,
        result: Ok(FetchedProfile {
            content: "proxies: [{name: Imported, type: direct}]\nrules: [MATCH,DIRECT]\n".into(),
            proxies: 1,
            groups: 0,
            user_info: None,
            suggested_name: "自动命名".into(),
        }),
    });
    assert!(!app.live.as_ref().unwrap().pending);
    assert!(app.status.contains("1 个节点"));
    let Modal::Form { fields, error, .. } = app.modal.as_ref().unwrap() else {
        panic!("import should keep the form open")
    };
    assert!(error.is_empty());
    assert!(fields
        .iter()
        .find(|field| field.key == "content")
        .unwrap()
        .value
        .contains("Imported"));
    assert_eq!(
        fields
            .iter()
            .find(|field| field.key == "name")
            .unwrap()
            .value,
        "自动命名"
    );
}

#[test]
fn profile_link_import_preserves_a_name_already_entered_by_the_user() {
    let mut app = app();
    app.form(
        "订阅配置",
        vec![
            Field::new(
                "url",
                "订阅文件链接",
                "https://example.com/profile.yaml",
                Kind::Text,
            ),
            Field::new("content", "订阅配置 YAML", "", Kind::Multiline),
            Field::new("name", "名称", "我的订阅", Kind::Text),
        ],
        SaveTarget::Profile(None),
    );
    app.action(Action::ImportProfile);
    let request = match app.live.as_ref().unwrap().outbox.last().unwrap() {
        Command::ImportProfile { request, .. } => *request,
        command => panic!("unexpected command: {command:?}"),
    };
    app.handle_core(CoreEvent::ProfileImported {
        request,
        result: Ok(FetchedProfile {
            content: "proxies: [{name: Imported, type: direct}]\n".into(),
            proxies: 1,
            groups: 0,
            user_info: None,
            suggested_name: "服务商名称".into(),
        }),
    });
    let Modal::Form { fields, .. } = app.modal.as_ref().unwrap() else {
        panic!("import should keep the form open")
    };
    assert_eq!(
        fields
            .iter()
            .find(|field| field.key == "name")
            .unwrap()
            .value,
        "我的订阅"
    );
}

#[test]
fn invalid_profile_link_stays_in_the_form_without_queuing_a_request() {
    let mut app = app();
    app.form(
        "订阅配置",
        vec![
            Field::new("url", "订阅文件链接", "not-a-url", Kind::Text),
            Field::new("content", "订阅配置 YAML", "", Kind::Multiline),
        ],
        SaveTarget::Profile(None),
    );
    let before = app.live.as_ref().unwrap().outbox.len();
    app.action(Action::ImportProfile);
    assert_eq!(app.live.as_ref().unwrap().outbox.len(), before);
    assert!(matches!(&app.modal, Some(Modal::Form { error, .. }) if error.contains("HTTP(S)")));
}

#[test]
fn live_profile_form_opens_with_the_link_and_import_button_above_yaml() {
    let mut app = app();
    app.live.as_mut().unwrap().managed = Some(ManagedSettings {
        controller: "127.0.0.1:9090".into(),
        secret: String::new(),
        port: 7890,
        binary: "/bin/true".into(),
    });
    app.navigate(Page::Profiles);
    app.command('a');
    let Modal::Form {
        title,
        fields,
        active,
        ..
    } = app.modal.as_ref().unwrap()
    else {
        panic!("expected live profile form")
    };
    assert!(title.contains("链接导入"));
    assert_eq!(*active, 0);
    assert_eq!(fields[0].key, "url");
    assert_eq!(fields[1].key, "content");
    if let Some(Modal::Form { fields, .. }) = &mut app.modal {
        let url = fields.iter_mut().find(|field| field.key == "url").unwrap();
        url.value = "https://example.com/minimum.yaml".into();
        url.cursor = url.value.len();
    }
    app.live.as_mut().unwrap().pending = true;
    let mut terminal = Terminal::new(TestBackend::new(76, 24)).unwrap();
    terminal.draw(|frame| ui::draw(frame, &mut app)).unwrap();
    let import_area = app
        .hits
        .iter()
        .rev()
        .find_map(|(area, action)| matches!(action, Action::ImportProfile).then_some(*area))
        .expect("import button hit area");
    assert_eq!(import_area.height, 2);
    app.mouse(crossterm::event::MouseEvent {
        kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
        column: import_area.right() - 1,
        row: import_area.bottom() - 1,
        modifiers: crossterm::event::KeyModifiers::NONE,
    });
    let request = match app.live.as_ref().unwrap().outbox.last() {
        Some(Command::ImportProfile { request, url, .. }) => {
            assert_eq!(url, "https://example.com/minimum.yaml");
            *request
        }
        command => panic!("unexpected command: {command:?}"),
    };
    assert!(app.live.as_ref().unwrap().pending);
    app.handle_core(CoreEvent::Completed(Ok(())));
    app.handle_core(CoreEvent::ProfileImported {
        request,
        result: Ok(FetchedProfile {
            content: "proxies: [{name: Imported, type: direct}]\n".into(),
            proxies: 1,
            groups: 0,
            user_info: None,
            suggested_name: "小窗口订阅".into(),
        }),
    });
    let Modal::Form { fields, error, .. } = app.modal.as_ref().unwrap() else {
        panic!("import should keep the form open")
    };
    assert!(error.is_empty());
    assert_eq!(
        fields
            .iter()
            .find(|field| field.key == "name")
            .unwrap()
            .value,
        "小窗口订阅"
    );
}

#[test]
fn live_home_port_form_applies_with_plain_s_and_tun_requests_privilege_setup() {
    let mut app = app();
    app.live.as_mut().unwrap().managed = Some(ManagedSettings {
        controller: "127.0.0.1:9090".into(),
        secret: String::new(),
        port: 7890,
        binary: "/bin/true".into(),
    });
    app.selected = 3;
    app.activate();
    let Modal::Form { fields, .. } = app.modal.as_mut().unwrap() else {
        panic!("expected mixed port form")
    };
    fields[0].value = "7891".into();
    fields[0].cursor = 4;
    app.key(crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Char('s'),
        crossterm::event::KeyModifiers::NONE,
    ));
    assert!(matches!(
        app.live.as_ref().unwrap().outbox.last(),
        Some(Command::Workspace(clash_verge_tui::workspace::WorkspaceCommand::Settings(values)))
            if values.get("mixed_port").is_some_and(|value| value == "7891")
    ));

    app.handle_core(CoreEvent::Completed(Ok(())));
    app.selected = 1;
    app.activate();
    assert!(matches!(
        app.modal,
        Some(Modal::Confirm {
            target: clash_verge_tui::app::Confirm::TunService,
            ..
        })
    ));
    app.key(crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Enter,
        crossterm::event::KeyModifiers::NONE,
    ));
    let Modal::Form { fields, target, .. } = app.modal.as_mut().unwrap() else {
        panic!("expected in-TUI password form")
    };
    assert!(matches!(target, SaveTarget::TunServicePassword));
    fields[0].value = "fixture-password".into();
    fields[0].cursor = fields[0].value.len();
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    terminal.draw(|frame| ui::draw(frame, &mut app)).unwrap();
    let mut screen = String::new();
    for cell in terminal.backend().buffer().content() {
        screen.push_str(cell.symbol());
    }
    assert!(!screen.contains("fixture-password"));
    assert!(screen.contains("••••"));
    app.key(crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Enter,
        crossterm::event::KeyModifiers::NONE,
    ));
    assert!(matches!(
        app.live.as_ref().unwrap().outbox.last(),
        Some(Command::InstallTunService { password })
            if password.expose() == "fixture-password"
    ));
    assert!(!format!("{:?}", app.live.as_ref().unwrap().outbox.last()).contains("fixture-password"));
    app.handle_core(CoreEvent::TunServiceInstalled(Ok(())));
    assert!(app.restart_core);
    app.live.as_mut().unwrap().tun_capable = true;
    app.resume_tun_after_restart();
    assert!(matches!(
        app.live.as_ref().unwrap().outbox.last(),
        Some(Command::Workspace(clash_verge_tui::workspace::WorkspaceCommand::Settings(values)))
            if values.get("tun").is_some_and(|value| value == "开启")
    ));
}

#[test]
fn completed_tun_settings_request_a_managed_core_restart() {
    let mut app = app();
    app.live.as_mut().unwrap().managed = Some(ManagedSettings {
        controller: "127.0.0.1:9090".into(),
        secret: String::new(),
        port: 7890,
        binary: "/bin/true".into(),
    });
    app.live.as_mut().unwrap().tun_capable = true;
    app.state.settings.insert("tun".into(), "开启".into());
    app.live
        .as_mut()
        .unwrap()
        .workspace
        .preferences
        .insert("tun".into(), "开启".into());

    let fields = vec![
        Field::new("tun", "虚拟网卡模式", "关闭", Kind::Toggle),
        Field::new("tun_device", "网卡名称", "cvtun0", Kind::Text),
    ];
    app.save_live_form(&fields, &SaveTarget::Settings(0));
    assert!(matches!(
        app.live.as_ref().unwrap().outbox.last(),
        Some(Command::Workspace(clash_verge_tui::workspace::WorkspaceCommand::Settings(values)))
            if values.get("tun").is_some_and(|value| value == "关闭")
    ));

    let live = app.live.as_ref().unwrap();
    let mut state = live.workspace.clone();
    state.preferences.insert("tun".into(), "关闭".into());
    state.overrides.insert(
        "tun".into(),
        serde_yaml_ng::from_str("enable: false\ndevice: cvtun0\n").unwrap(),
    );
    app.handle_core(CoreEvent::WorkspaceRestart(Box::new(
        clash_verge_tui::workspace::WorkspaceSnapshot {
            profiles: live.profiles.clone(),
            active: app.state.active_profile,
            state,
        },
    )));
    app.handle_core(CoreEvent::Completed(Ok(())));
    assert!(app.restart_core);
    assert!(app.status.contains("正在重启"));
}

#[test]
fn tun_service_settings_confirm_password_and_preserve_tun_state() {
    use clash_verge_tui::app::Confirm;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    for (width, height) in [(76, 24), (120, 40)] {
        for uninstall in [false, true] {
            let mut a = app();
            a.live.as_mut().unwrap().managed = Some(ManagedSettings {
                controller: "127.0.0.1:9090".into(),
                secret: String::new(),
                port: 7890,
                binary: "/bin/true".into(),
            });
            a.state.settings.insert("tun".into(), "关闭".into());
            a.navigate(Page::Settings);
            let name = if uninstall {
                "卸载 TUN 权限服务"
            } else {
                "安装 / 修复 TUN 权限服务"
            };
            let id = clash_verge_tui::settings::sections()
                .iter()
                .position(|s| s.name == name)
                .unwrap();
            a.selected = a.rows().iter().position(|r| r.id == id).unwrap();
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal.draw(|f| ui::draw(f, &mut a)).unwrap();
            assert!(a
                .hits
                .iter()
                .any(|(_, action)| matches!(action, Action::Select(i) if *i == a.selected)));
            a.activate();
            assert!(matches!(a.modal, Some(Modal::Confirm { .. })));
            assert!(a.live.as_ref().unwrap().outbox.is_empty());
            a.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
            assert!(a.modal.is_none());
            a.activate();
            assert!(
                matches!(&a.modal, Some(Modal::Confirm {target, ..}) if matches!(target, Confirm::UninstallTunService) == uninstall)
            );
            a.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            let Some(Modal::Form { fields, target, .. }) = &mut a.modal else {
                panic!("password form missing")
            };
            assert!(matches!(target, SaveTarget::UninstallTunServicePassword) == uninstall);
            assert!(matches!(fields[0].kind, Kind::Secret));
            fields[0].value = "fixture-password".into();
            terminal.draw(|f| ui::draw(f, &mut a)).unwrap();
            let mut screen = String::new();
            for y in 0..height {
                let mut x = 0;
                while x < width {
                    let symbol = terminal.backend().buffer()[(x, y)].symbol();
                    screen.push_str(symbol);
                    x += unicode_width::UnicodeWidthStr::width(symbol).max(1) as u16;
                }
                screen.push('\n');
            }
            assert!(!screen.contains("fixture-password"));
            assert!(screen.contains(if uninstall {
                "Enter 卸载服务"
            } else {
                "Enter 安装服务"
            }));
            a.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            assert!(
                matches!(
                    a.live.as_ref().unwrap().outbox.last(),
                    Some(Command::UninstallTunService { .. })
                ) == uninstall
            );
            assert!(!format!("{:?}", a.live.as_ref().unwrap().outbox).contains("fixture-password"));
            a.handle_core(if uninstall {
                CoreEvent::TunServiceUninstalled(Ok(()))
            } else {
                CoreEvent::TunServiceInstalled(Ok(()))
            });
            assert_eq!(a.live.as_ref().unwrap().tun_capable, !uninstall);
            assert!(!a.restart_core);
            assert_eq!(a.state.value("tun"), "关闭");
            if uninstall {
                a.state.settings.insert("tun".into(), "开启".into());
                a.activate();
                assert!(a.modal.is_none());
                assert!(a.status.contains("请先关闭"));
            }
        }
    }
}
#[test]
fn quit_prompt_defers_owned_cores_until_a_background_choice_is_made() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let mut a = app();
    a.owns_core = true;
    a.key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
    assert!(!a.quit);
    assert!(matches!(&a.modal, Some(Modal::Quit { selected: 0 })));
    a.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(!a.quit && a.modal.is_none() && !a.background_on_exit);
    a.key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
    a.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(a.quit && a.background_on_exit);
    let mut b = app();
    b.owns_core = true;
    b.key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
    b.key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    b.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(b.quit && !b.background_on_exit);
    let mut c = app();
    c.key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
    assert!(c.quit && c.modal.is_none());
}
#[test]
fn quit_prompt_renders_choices_and_mouse_hits_in_every_language() {
    for language in ["zh-CN", "zh-TW", "en"] {
        let mut a = app();
        a.owns_core = true;
        a.state.settings.insert("language".into(), language.into());
        a.sync_language();
        a.key(crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char('q'),
            crossterm::event::KeyModifiers::NONE,
        ));
        let mut terminal = Terminal::new(TestBackend::new(76, 24)).unwrap();
        terminal.draw(|frame| ui::draw(frame, &mut a)).unwrap();
        let mut screen = String::new();
        for y in 0..24 {
            let mut x = 0;
            while x < 76 {
                let symbol = terminal.backend().buffer()[(x, y)].symbol();
                screen.push_str(symbol);
                x += unicode_width::UnicodeWidthStr::width(symbol).max(1) as u16;
            }
            screen.push('\n');
        }
        let expected = match language {
            "en" => [
                "Keep the core and system proxy running in the background?",
                "Keep in background",
                "Quit and stop the core",
            ],
            "zh-TW" => ["關閉介面後是否保持背景執行？", "背景執行", "結束並停止核心"],
            _ => ["关闭界面后是否保持后台运行？", "后台运行", "退出并停止内核"],
        };
        for text in expected {
            assert!(screen.contains(text), "{language}: {text}");
        }
        let actions: Vec<_> = a
            .hits
            .iter()
            .map(|(_, action)| format!("{action:?}"))
            .collect();
        assert!(actions.contains(&"QuitBackground".to_string()));
        assert!(actions.contains(&"QuitStop".to_string()));
        assert!(actions.contains(&"Cancel".to_string()));
    }
}

#[test]
fn home_update_events_allow_retry_and_restart_without_blocking_controller_actions() {
    use clash_verge_tui::updater::{Event, Phase};
    let mut app = app();
    app.handle_core(CoreEvent::ApplicationUpdate(Event::Checked(Ok(Some(
        semver::Version::new(9, 0, 0),
    )))));
    assert!(app.modal.is_none());
    app.action(Action::UpdateApplication);
    assert!(matches!(
        app.live.as_ref().unwrap().outbox.last(),
        Some(Command::ApplicationUpdate(_))
    ));
    assert!(!app.live.as_ref().unwrap().pending);
    let count = app.live.as_ref().unwrap().outbox.len();
    app.action(Action::UpdateApplication);
    assert_eq!(app.live.as_ref().unwrap().outbox.len(), count);
    app.handle_core(CoreEvent::ApplicationUpdate(Event::Finished(Err(
        "fixture error".into(),
    ))));
    assert!(matches!(app.application_update.phase, Phase::Failed(_)));
    app.action(Action::UpdateApplication);
    assert_eq!(app.live.as_ref().unwrap().outbox.len(), count + 1);
    app.handle_core(CoreEvent::ApplicationUpdate(Event::Finished(Ok(
        "/tmp/fixture-bin".into(),
    ))));
    app.action(Action::UpdateApplication);
    assert!(app.restart_app && app.quit);
}

#[test]
fn rule_mode_opens_the_group_used_by_rules_and_global_mode_opens_global() {
    let mut app = app();
    let mut snap = snapshot();
    snap.proxies["proxies"]["GLOBAL"] =
        json!({"type":"Selector","all":["Main / #?"],"now":"Main / #?"});
    snap.rules["rules"]
        .as_array_mut()
        .unwrap()
        .push(json!({"type":"Match","proxy":"Main / #?"}));
    app.handle_core(CoreEvent::Snapshot(Box::new(snap.clone())));
    app.navigate(Page::Proxies);
    assert_eq!(app.state.groups[app.sub].name, "Main / #?");
    let manual = app
        .state
        .groups
        .iter()
        .position(|group| group.name == "AUTO")
        .unwrap();
    app.sub = manual;
    app.handle_core(CoreEvent::Snapshot(Box::new(snap.clone())));
    assert_eq!(
        app.state.groups[app.sub].name, "AUTO",
        "refresh preserves manual selection"
    );
    snap.config["mode"] = "global".into();
    app.handle_core(CoreEvent::Snapshot(Box::new(snap)));
    app.navigate(Page::Home);
    app.navigate(Page::Proxies);
    assert_eq!(app.state.groups[app.sub].name, "GLOBAL");
}

#[test]
fn home_update_mouse_click_and_keyboard_focus_use_the_visible_button() {
    use clash_verge_tui::{
        app::HomeFocus,
        updater::{Event, Phase},
    };
    use crossterm::event::{
        KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    };
    for (width, height) in [(76, 24), (120, 40)] {
        let mut app = app();
        app.handle_core(CoreEvent::ApplicationUpdate(Event::Checked(Ok(Some(
            semver::Version::new(9, 0, 0),
        )))));
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| ui::draw(frame, &mut app)).unwrap();
        let area = app
            .hits
            .iter()
            .find(|(_, action)| matches!(action, Action::UpdateApplication))
            .unwrap()
            .0;
        app.mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: area.x + area.width / 2,
            row: area.y,
            modifiers: KeyModifiers::NONE,
        });
        assert!(matches!(
            app.live.as_ref().unwrap().outbox.last(),
            Some(Command::ApplicationUpdate(_))
        ));
        app.handle_core(CoreEvent::ApplicationUpdate(Event::Finished(Err(
            "fixture".into(),
        ))));
        app.home_focus = HomeFocus::Update;
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(matches!(
            app.application_update.phase,
            Phase::Downloading { .. }
        ));
    }
}

#[test]
fn hidden_nested_url_test_groups_stay_hidden_resolve_active_leaf_delay_and_render_candidates() {
    let mut app = app();
    let mut snap = snapshot();
    snap.proxies = json!({
        "proxies": {
            "GLOBAL": {"type": "Selector", "hidden": false, "all": ["PROXY", "Alpha", "Beta", "DIRECT"], "now": "PROXY"},
            "PROXY": {"type": "Selector", "hidden": false, "all": ["Beta", "Alpha", "DIRECT"], "now": "Alpha"},
            "Alpha": {
                "type": "URLTest",
                "hidden": true,
                "all": ["Alpha-Best", "Alpha-Backup", "Alpha-Origin"],
                "now": "Alpha-Backup",
                "history": [{"delay": 420}]
            },
            "Beta": {
                "type": "URLTest",
                "hidden": true,
                "all": ["Beta-Best", "Beta-Origin"],
                "now": "Beta-Best",
                "history": []
            },
            "Alpha-Best": {"type": "VMess", "history": [{"delay": 180}]},
            "Alpha-Backup": {"type": "VMess", "history": [{"delay": 28}]},
            "Alpha-Origin": {"type": "VMess", "history": []},
            "Beta-Best": {"type": "VMess", "history": [{"delay": 55}]},
            "Beta-Origin": {"type": "VMess", "history": [{"delay": 0}]},
            "DIRECT": {"type": "Direct", "history": []}
        }
    });
    snap.rules = json!({"rules": [{"type": "Match", "payload": "", "proxy": "PROXY"}]});
    app.handle_core(CoreEvent::Snapshot(Box::new(snap)));
    app.navigate(Page::Proxies);

    let group_names: Vec<&str> = app.state.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(group_names, vec!["GLOBAL", "PROXY"]);
    assert_eq!(app.state.groups[app.sub].name, "PROXY");

    let rows = app.rows();
    assert_eq!(rows.len(), 3);
    assert_eq!(app.state.nodes[rows[0].id].name, "Beta");
    assert_eq!(app.state.nodes[rows[1].id].name, "Alpha");
    assert_eq!(app.state.nodes[rows[2].id].name, "DIRECT");
    assert_eq!(rows[0].cells[1], "Beta → Beta-Best");
    assert_eq!(rows[0].cells[4], "55 ms");
    assert_eq!(rows[1].cells[1], "Alpha → Alpha-Backup");
    assert_eq!(rows[1].cells[4], "28 ms");

    app.selected = 0;
    app.activate();
    assert!(
        matches!(app.live.as_ref().unwrap().outbox.last(), Some(Command::Select { group, node }) if group == "PROXY" && node == "Beta")
    );
    app.handle_core(CoreEvent::Completed(Ok(())));
    app.command('c');
    assert!(
        matches!(app.live.as_ref().unwrap().outbox.last(), Some(Command::Unfix(group)) if group == "Beta")
    );

    app.selected = 1;
    for (width, height) in [(76, 24), (120, 40)] {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| ui::draw(frame, &mut app)).unwrap();
        let buffer = terminal.backend().buffer();
        let mut text = String::new();
        for y in 0..height {
            let mut skip = false;
            for x in 0..width {
                if skip {
                    skip = false;
                    continue;
                }
                let sym = buffer[(x, y)].symbol();
                if unicode_width::UnicodeWidthStr::width(sym) > 1 {
                    skip = true;
                }
                text.push_str(sym);
            }
            text.push('\n');
        }
        assert!(
            text.contains("Alpha → Alpha-Backup"),
            "{width}x{height}:\n{text}"
        );
        assert!(text.contains("优选候选："), "{width}x{height}:\n{text}");
        assert!(
            text.contains("[✓] Alpha-Backup 28 ms"),
            "{width}x{height}:\n{text}"
        );
    }

    app.state.settings.insert("language".into(), "en".into());
    app.sync_language();
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    terminal.draw(|frame| ui::draw(frame, &mut app)).unwrap();
    let buffer = terminal.backend().buffer();
    let text: String = (0..40)
        .map(|y| {
            (0..120)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("Candidates:"), "{text}");
}

fn render_text(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| ui::draw(frame, app)).unwrap();
    let buffer = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..height {
        let mut x = 0;
        while x < width {
            let sym = buffer[(x, y)].symbol();
            text.push_str(sym);
            x += unicode_width::UnicodeWidthStr::width(sym).max(1) as u16;
        }
        text.push('\n');
    }
    text
}

#[test]
fn pending_waiting_display_renders_spinner_banner_and_inline_indicators_across_sizes_and_languages()
{
    use clash_verge_tui::live::{PendingKind, PendingOp, SPINNER_FRAMES};

    for (language, working_badge, switching_label, import_label) in [
        ("zh-CN", "处理中", "正在切换节点", "导入中"),
        ("zh-TW", "處理中", "正在切換節點", "匯入中"),
        ("en", "Working", "Switching node", "Importing"),
    ] {
        for theme in ["深色", "浅色"] {
            let mut a = app();
            a.state.settings.insert("language".into(), language.into());
            a.state.settings.insert("theme".into(), theme.into());
            a.sync_language();
            a.navigate(Page::Proxies);
            a.sub = a
                .state
                .groups
                .iter()
                .position(|g| g.name == "Main / #?")
                .unwrap();
            a.selected = 1;
            a.activate();
            assert!(a.is_animating());

            for (width, height) in [(120, 40), (76, 24), (60, 18)] {
                a.anim_tick = 2;
                let frame = SPINNER_FRAMES[2];
                let screen = render_text(&mut a, width, height);
                assert!(
                    screen.contains(frame),
                    "{language} {theme} {width}x{height} missing spinner {frame}:\n{screen}"
                );
                assert!(
                    screen.contains(switching_label),
                    "{language} {theme} {width}x{height} missing label {switching_label}:\n{screen}"
                );
                assert!(
                    screen.contains("Second"),
                    "{language} {theme} {width}x{height} missing target node:\n{screen}"
                );
                assert!(
                    screen.contains(&format!("{frame} Second")),
                    "{language} {theme} {width}x{height} missing inline node spinner:\n{screen}"
                );
                if width >= 76 {
                    assert!(
                        screen.contains(working_badge),
                        "{language} {theme} {width}x{height} missing waiting banner badge:\n{screen}"
                    );
                }
                assert!(
                    screen.contains("[✓]"),
                    "{language} {theme} {width}x{height} must preserve [✓] checkbox"
                );
            }

            // Profile link import shows animated button independently in the modal.
            a.handle_core(CoreEvent::Completed(Ok(())));
            a.live.as_mut().unwrap().managed = Some(ManagedSettings {
                controller: "127.0.0.1:9090".into(),
                secret: String::new(),
                port: 7890,
                binary: "/bin/true".into(),
            });
            a.navigate(Page::Profiles);
            a.command('a');
            if let Some(Modal::Form { fields, .. }) = &mut a.modal {
                let url = fields.iter_mut().find(|f| f.key == "url").unwrap();
                url.value = "https://example.com/sub.yaml".into();
                url.cursor = url.value.len();
            }
            a.action(Action::ImportProfile);
            a.anim_tick = 3;
            let mut modal_terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
            modal_terminal
                .draw(|frame| ui::draw(frame, &mut a))
                .unwrap();
            let buf = modal_terminal.backend().buffer();
            let mut modal_screen = String::new();
            let mut hint_spinner_fg = None;
            let import_hint_prefix = format!(
                "{} {}",
                SPINNER_FRAMES[3],
                clash_verge_tui::locale::translate("正在下载并校验订阅配置…", a.language)
            );
            for y in 0..40 {
                let mut row = String::new();
                let mut x = 0;
                while x < 120 {
                    let sym = buf[(x, y)].symbol();
                    row.push_str(sym);
                    x += unicode_width::UnicodeWidthStr::width(sym).max(1) as u16;
                }
                if row.contains(&import_hint_prefix) {
                    if let Some(col) =
                        (0..120).find(|&cx| buf[(cx, y)].symbol() == SPINNER_FRAMES[3])
                    {
                        hint_spinner_fg = Some(buf[(col, y)].fg);
                    }
                }
                modal_screen.push_str(&row);
                modal_screen.push('\n');
            }
            assert!(
                modal_screen.contains(&format!("[ {} {} ]", SPINNER_FRAMES[3], import_label)),
                "{language} {theme} modal import button missing spinner:\n{modal_screen}"
            );
            assert!(
                modal_screen.contains(&import_hint_prefix),
                "{language} {theme} modal import hint missing spinner/progress:\n{modal_screen}"
            );
            let expected_cyan = if theme == "浅色" {
                ratatui::style::Color::Rgb(14, 116, 144)
            } else {
                ratatui::style::Color::Rgb(92, 207, 230)
            };
            assert_eq!(
                hint_spinner_fg,
                Some(expected_cyan),
                "{language} {theme} modal import hint should render in cyan, not red"
            );
            a.modal = None;

            // Home quick-control row & connecting vs reconnecting badges.
            a.navigate(Page::Home);
            a.live.as_mut().unwrap().set_pending(
                PendingOp::new(PendingKind::SwitchMode, "正在切换代理模式").with_target("全局"),
            );
            a.anim_tick = 1;
            let home_pending = render_text(&mut a, 120, 40);
            assert!(
                home_pending.contains(SPINNER_FRAMES[1]),
                "{language} {theme} home pending missing spinner:\n{home_pending}"
            );
            a.live.as_mut().unwrap().clear_pending();

            // Startup connecting vs dropped reconnecting distinction.
            a.live.as_mut().unwrap().connected = false;
            a.live.as_mut().unwrap().ever_connected = false;
            let connecting = render_text(&mut a, 120, 40);
            assert!(
                connecting.contains(SPINNER_FRAMES[1]),
                "{language} connecting state should animate:\n{connecting}"
            );
            a.live.as_mut().unwrap().ever_connected = true;
            let reconnecting = render_text(&mut a, 120, 40);
            assert_ne!(
                connecting, reconnecting,
                "connecting and reconnecting states should be visually distinct"
            );
        }
    }
}

#[test]
fn live_toolbars_and_narrow_rules_preserve_valid_actions_and_checkbox_column() {
    let mut a = app();
    // Profiles -> Enhancements (sub == 1) must not expose dead v YAML / i details buttons.
    a.navigate(Page::Profiles);
    a.sub = 1;
    let enh = render_text(&mut a, 120, 40);
    assert!(enh.contains("a 新建"), "{enh}");
    assert!(!enh.contains("v YAML"), "{enh}");
    assert!(!enh.contains("i 详情"), "{enh}");
    assert!(!a
        .hits
        .iter()
        .any(|(_, action)| matches!(action, Action::Key('v') | Action::Key('i'))));

    // Logs live toolbar exposes x 导出.
    a.navigate(Page::Logs);
    let logs = render_text(&mut a, 120, 40);
    assert!(logs.contains("x 导出"), "{logs}");
    assert!(a
        .hits
        .iter()
        .any(|(_, action)| matches!(action, Action::Key('x'))));

    // Narrow Rules table retains the [✓]/[ ] status column.
    a.navigate(Page::Rules);
    a.sub = 0;
    for (w, h) in [(60, 18), (76, 24)] {
        let screen = render_text(&mut a, w, h);
        assert!(
            screen.contains("[✓]") || screen.contains("[ ]"),
            "narrow Rules {w}x{h} dropped checkbox column:\n{screen}"
        );
    }
}

#[test]
fn multiline_editor_renders_large_profile_viewport_with_cursor_visible() {
    let mut a = app();
    let mut large = String::with_capacity(20_000 * 32);
    for i in 0..20_000 {
        large.push_str(&format!("  - {{name: node-{i:05}, type: direct}}\n"));
    }
    large.push_str("  - {name: cursor-tail-node, type: direct}");
    let field = Field::new("content", "订阅配置 YAML", &large, Kind::Multiline);
    a.form("编辑 YAML", vec![field], SaveTarget::ProfileContent(0));
    let screen = render_text(&mut a, 120, 40);
    assert!(
        screen.contains("cursor-tail-node"),
        "viewport should scroll to tail cursor line:\n{screen}"
    );
}

#[test]
fn about_settings_check_for_updates_checks_installs_and_restarts() {
    use clash_verge_tui::updater::{Command as UpdateCommand, Event, Phase};
    let mut a = app();
    a.navigate(Page::Settings);
    a.sub = 4; // 关于
    let rows = a.rows();
    let idx = rows
        .iter()
        .position(|r| r.cells[0] == "检查更新")
        .expect("Check for updates row in About settings");
    a.selected = idx;

    // Enter triggers update check and updates row description with spinner.
    a.activate();
    assert!(matches!(
        a.live.as_ref().unwrap().outbox.last(),
        Some(Command::ApplicationUpdate(UpdateCommand::Check))
    ));
    assert!(matches!(a.application_update.phase, Phase::Checking));
    assert!(a.rows()[idx].cells[1].contains("正在检查更新…"));

    // Receiving an available release exposes version + Enter triggers install.
    a.handle_core(CoreEvent::ApplicationUpdate(Event::Checked(Ok(Some(
        semver::Version::new(9, 0, 0),
    )))));
    assert!(a.rows()[idx].cells[1].contains("v9.0.0"));
    a.activate();
    assert!(matches!(
        a.live.as_ref().unwrap().outbox.last(),
        Some(Command::ApplicationUpdate(UpdateCommand::Install(v))) if *v == semver::Version::new(9, 0, 0)
    ));

    // Installed state lets Enter restart the application.
    a.handle_core(CoreEvent::ApplicationUpdate(Event::Finished(Ok(
        "/tmp/fixture-bin".into(),
    ))));
    assert!(a.rows()[idx].cells[1].contains("Enter 重启生效"));
    a.activate();
    assert!(a.restart_app && a.quit);

    // English localization renders properly.
    a.restart_app = false;
    a.quit = false;
    a.application_update.phase = Phase::Idle;
    a.application_update.latest = None;
    a.state.settings.insert("language".into(), "en".into());
    a.sync_language();
    let en = render_text(&mut a, 120, 40);
    assert!(en.contains("Check for updates"), "{en}");
}
