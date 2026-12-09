// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
use super::*;
use crossterm::event::KeyModifiers;
use pretty_assertions::assert_eq;

#[test]
fn gov_cloud_guidance_requires_acknowledgement() {
    let mut state = BedrockState::guidance();
    insta::assert_snapshot!("gov_cloud_warning", render_visible(&state));
    assert!(!state.handle_guidance_key_event(&KeyEvent::new_with_kind(
        KeyCode::Enter,
        KeyModifiers::NONE,
        KeyEventKind::Repeat,
    )));
    assert!(state.handle_guidance_key_event(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)));

    let area = Rect::new(0, 0, 72, 24);
    let mut buffer = Buffer::empty(area);
    state.render(area, &mut buffer, /*error*/ None);
    assert!(
        buffer
            .content
            .iter()
            .any(|cell| cell.symbol().contains(GOV_CLOUD_GUIDANCE_URL))
    );
}

#[test]
fn gov_cloud_guidance_scrolls_in_short_panes() {
    let mut state = BedrockState::guidance();
    let area = Rect::new(0, 0, 24, 6);
    let initial = render_visible_at(&state, area);
    insta::assert_snapshot!("gov_cloud_warning_short", initial);

    // Even a one-row disclosure viewport must expose every line and the link.
    for height in [6, 2] {
        let area = Rect::new(0, 0, 24, height);
        let top = render_visible_at(&state, area);
        let mut seen = String::new();
        let mut saw_link = false;
        for _ in 0..20 {
            let mut buffer = Buffer::empty(area);
            state.render(area, &mut buffer, /*error*/ None);
            saw_link |= buffer
                .content
                .iter()
                .any(|cell| cell.symbol().contains(GOV_CLOUD_GUIDANCE_URL));
            for y in area.top()..area.bottom() {
                seen.push_str(&crate::test_backend::visible_row(&buffer, y));
            }
            assert!(render_visible_at(&state, area).contains("我已了解"));
            assert!(
                !state.handle_guidance_key_event(&KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
            );
        }
        assert!(seen.contains("在 AWS GovCloud 中使用"));
        assert!(seen.contains("Codex"));
        assert!(seen.contains("后再继续。"));
        assert!(
            saw_link,
            "the guidance link remains reachable while scrolling"
        );
        for _ in 0..20 {
            state.handle_guidance_key_event(&KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
            render_visible_at(&state, area);
        }
        assert_eq!(render_visible_at(&state, area), top);
    }
    assert_eq!(render_visible_at(&state, area), initial);
    state.handle_guidance_key_event(&KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    render_visible(&state);
    assert_eq!(render_visible_at(&state, area), initial);
}

fn render_visible(state: &BedrockState) -> String {
    render_visible_at(state, Rect::new(0, 0, 72, 24))
}

fn render_visible_at(state: &BedrockState, area: Rect) -> String {
    let mut buffer = Buffer::empty(area);
    state.render(area, &mut buffer, /*error*/ None);
    let mut rows = (area.top()..area.bottom())
        .map(|y| {
            crate::test_backend::visible_row(&buffer, y)
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>();
    while rows.last().is_some_and(String::is_empty) {
        rows.pop();
    }
    rows.join("\n")
}

#[test]
fn discovery_prioritizes_profiles_and_groups_other_sign_in_methods() {
    let discovering = BedrockState::discovering(RequestId::Integer(1));
    insta::assert_snapshot!(render_visible(&discovering), @"
    > 设置 Amazon Bedrock

      正在检查现有 AWS 凭据…
    ");

    let mut configuring = discovering;
    configuring.view = BedrockView::Configuring(RequestId::Integer(2));
    insta::assert_snapshot!(render_visible(&configuring), @"
    > 设置 Amazon Bedrock

      正在设置 Amazon Bedrock…

      按 esc 返回
    ");
    assert!(
        configuring
            .handle_key_event(&KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
            .is_none()
    );
    assert!(matches!(
        configuring.view,
        BedrockView::Methods(BedrockMethodList::Detected)
    ));

    let profile = BedrockAwsProfile {
        name: "engineering".to_string(),
        region: Some("us-east-2".to_string()),
    };
    let environment = BedrockEnvironmentCredential {
        credential_type: AwsCredentialType::AccessKeys,
        region: Some("us-west-2".to_string()),
    };
    for (profiles, environment_credentials, expected) in [
        (
            vec![profile.clone()],
            vec![environment.clone()],
            vec![
                BedrockMethod::Profile(0),
                BedrockMethod::Environment,
                BedrockMethod::OtherMethods,
            ],
        ),
        (
            vec![
                profile.clone(),
                BedrockAwsProfile {
                    name: "production".to_string(),
                    region: Some("us-west-2".to_string()),
                },
            ],
            vec![environment.clone()],
            vec![
                BedrockMethod::Profile(0),
                BedrockMethod::Profile(1),
                BedrockMethod::Environment,
                BedrockMethod::OtherMethods,
            ],
        ),
        (
            Vec::new(),
            vec![environment],
            vec![BedrockMethod::Environment, BedrockMethod::OtherMethods],
        ),
        (
            Vec::new(),
            Vec::new(),
            vec![
                BedrockMethod::ManualProfile,
                BedrockMethod::AccessKeys,
                BedrockMethod::EnvironmentInstructions,
                BedrockMethod::ApiKey,
            ],
        ),
    ] {
        let state = BedrockState::discovered(BedrockDiscoverResponse {
            profiles,
            environment_credentials,
        });
        assert_eq!(state.methods(), expected);
    }

    let mut profile_and_bearer = BedrockState::discovered(BedrockDiscoverResponse {
        profiles: vec![profile.clone()],
        environment_credentials: vec![BedrockEnvironmentCredential {
            credential_type: AwsCredentialType::BedrockApiKey,
            region: Some("us-east-2".to_string()),
        }],
    });
    assert_eq!(
        profile_and_bearer.methods(),
        vec![
            BedrockMethod::Profile(0),
            BedrockMethod::Environment,
            BedrockMethod::OtherMethods,
        ]
    );
    insta::assert_snapshot!(render_visible(&profile_and_bearer), @"
    > 设置 Amazon Bedrock

      检测到 AWS 配置：engineering
      区域：us-east-2

    > 1. 使用 engineering 继续
         使用现有 AWS 凭据

      2. 使用检测到的凭据继续
         使用服务器环境中的 Bedrock API 密钥

      3. 其他 AWS 登录方式
         使用其他配置、访问密钥、环境变量或 Bedrock API 密钥


      按 enter 继续
      按 esc 返回
    ");
    profile_and_bearer.select_method(BedrockMethod::OtherMethods);
    assert_eq!(
        profile_and_bearer.methods(),
        vec![
            BedrockMethod::ManualProfile,
            BedrockMethod::AccessKeys,
            BedrockMethod::EnvironmentInstructions,
            BedrockMethod::ApiKey,
        ]
    );
    insta::assert_snapshot!(render_visible(&profile_and_bearer), @"
    > 设置 Amazon Bedrock

      选择 AWS 身份验证方式。

    > 1. AWS 配置
         使用 AWS SSO 或命名配置

      2. AWS 访问密钥
         输入访问密钥 ID 和秘密访问密钥

      3. 环境变量
         使用 shell 中导出的 AWS 凭据

      4. Bedrock API 密钥
         输入 Bedrock API 密钥


      按 enter 继续
      按 esc 返回
    ");

    let profile_state = BedrockState::discovered(BedrockDiscoverResponse {
        profiles: vec![profile],
        environment_credentials: Vec::new(),
    });
    insta::assert_snapshot!(render_visible(&profile_state), @"
    > 设置 Amazon Bedrock

      检测到 AWS 配置：engineering
      区域：us-east-2

    > 1. 使用 engineering 继续
         使用现有 AWS 凭据

      2. 其他 AWS 登录方式
         使用其他配置、访问密钥、环境变量或 Bedrock API 密钥


      按 enter 继续
      按 esc 返回
    ");

    let multiple_profiles = BedrockState::discovered(BedrockDiscoverResponse {
        profiles: vec![
            BedrockAwsProfile {
                name: "engineering".to_string(),
                region: Some("us-east-2".to_string()),
            },
            BedrockAwsProfile {
                name: "production".to_string(),
                region: Some("us-west-2".to_string()),
            },
        ],
        environment_credentials: Vec::new(),
    });
    insta::assert_snapshot!(render_visible(&multiple_profiles), @"
    > 设置 Amazon Bedrock

      选择 AWS 配置。

    > 1. engineering
         us-east-2

      2. production
         us-west-2

      3. 其他 AWS 登录方式
         使用其他配置、访问密钥、环境变量或 Bedrock API 密钥


      按 enter 继续
      按 esc 返回
    ");

    let environment_state = BedrockState::discovered(BedrockDiscoverResponse {
        profiles: Vec::new(),
        environment_credentials: vec![BedrockEnvironmentCredential {
            credential_type: AwsCredentialType::AccessKeys,
            region: Some("us-west-2".to_string()),
        }],
    });
    insta::assert_snapshot!(render_visible(&environment_state), @"
    > 设置 Amazon Bedrock

      在服务器环境中检测到 AWS 凭据。

    > 1. 使用检测到的凭据继续

      2. 其他 AWS 登录方式


      按 enter 继续
      按 esc 返回
    ");

    let empty_state = BedrockState::discovered(BedrockDiscoverResponse {
        profiles: Vec::new(),
        environment_credentials: Vec::new(),
    });
    insta::assert_snapshot!(render_visible(&empty_state), @"
    > 设置 Amazon Bedrock

      未找到 AWS 凭据。
      选择 AWS 身份验证方式。

    > 1. AWS 配置
         使用 AWS SSO 或命名配置

      2. AWS 访问密钥
         输入访问密钥 ID 和秘密访问密钥

      3. 环境变量
         使用 shell 中导出的 AWS 凭据

      4. Bedrock API 密钥
         输入 Bedrock API 密钥


      按 enter 继续
      按 esc 返回
    ");

    let mut many_profiles = BedrockState::discovered(BedrockDiscoverResponse {
        profiles: (0..12)
            .map(|index| BedrockAwsProfile {
                name: format!("engineering-{index}"),
                region: Some("us-east-2".to_string()),
            })
            .collect(),
        environment_credentials: Vec::new(),
    });
    many_profiles.highlighted = many_profiles.methods().len() - 1;
    let area = Rect::new(0, 0, 72, 10);
    let mut buffer = Buffer::empty(area);
    many_profiles.render(area, &mut buffer, /*error*/ None);
    let visible = (area.top()..area.bottom())
        .map(|y| crate::test_backend::visible_row(&buffer, y))
        .collect::<String>();
    assert!(visible.contains("其他 AWS 登录方式"));
    assert!(visible.contains("按 enter 继续"));
    assert!(visible.contains("按 esc 返回"));

    let narrow_area = Rect::new(0, 0, 24, 12);
    let mut narrow_buffer = Buffer::empty(narrow_area);
    empty_state.render(
        narrow_area,
        &mut narrow_buffer,
        Some("AWS credentials unavailable in this terminal".to_string()),
    );
    let narrow_visible = (narrow_area.top()..narrow_area.bottom())
        .map(|y| crate::test_backend::visible_row(&narrow_buffer, y))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(narrow_visible.contains("按 enter"));
    assert!(narrow_visible.contains("继续"));
    assert!(narrow_visible.contains("按 esc 返回"));
    assert!(narrow_visible.contains("AWS credentials"));
    assert!(narrow_visible.contains("unavailable"));
}

#[test]
fn credential_entries_share_region_and_keep_aws_secrets_hidden() {
    for (profiles, environment_credentials, method) in [
        (
            vec![BedrockAwsProfile {
                name: "engineering".to_string(),
                region: None,
            }],
            Vec::new(),
            BedrockMethod::Profile(0),
        ),
        (
            Vec::new(),
            vec![BedrockEnvironmentCredential {
                credential_type: AwsCredentialType::AccessKeys,
                region: None,
            }],
            BedrockMethod::Environment,
        ),
    ] {
        let mut state = BedrockState::discovered(BedrockDiscoverResponse {
            profiles,
            environment_credentials,
        });
        state.select_method(method);
        assert!(matches!(&state.view, BedrockView::RegionEntry { .. }));
        assert!(state.is_text_entry_active());
    }

    let mut access_keys = BedrockState::discovered(BedrockDiscoverResponse {
        profiles: Vec::new(),
        environment_credentials: Vec::new(),
    });
    access_keys.view = BedrockView::AccessKeyEntry {
        values: [
            "AKIAEXAMPLE".into(),
            "secret-value".into(),
            "session-value".into(),
        ],
        selected_field: 1,
    };
    let visible = render_visible(&access_keys);
    insta::assert_snapshot!(visible, @"
    > 设置 Amazon Bedrock

      输入 AWS 访问密钥。

      AWS 访问密钥 ID: AKIAEXAMPLE
    > AWS 秘密访问密钥: •••••••••••e
      AWS 会话令牌（可选）: •••••••••••••

      按 enter 继续
      按 esc 返回
    ");
    assert!(visible.contains("AKIAEXAMPLE"));
    assert!(visible.contains("AWS 秘密访问密钥: •••••••••••e"));
    assert!(!visible.contains("secret-value"));
    assert!(!visible.contains("session-value"));

    access_keys.handle_key_event(&KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
    assert!(render_visible(&access_keys).contains("AWS 秘密访问密钥: ••••••••••••x"));

    access_keys.handle_key_event(&KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    let visible = render_visible(&access_keys);
    insta::assert_snapshot!(visible, @"
    > 设置 Amazon Bedrock

      输入 AWS 访问密钥。

      AWS 访问密钥 ID: AKIAEXAMPLE
      AWS 秘密访问密钥: •••••••••••••
    > AWS 会话令牌（可选）: ••••••••••••e

      按 enter 继续
      按 esc 返回
    ");
    assert!(!visible.contains("secret-value"));
    assert!(!visible.contains("session-value"));

    access_keys.view = BedrockView::ApiKeyEntry("old-key".into());
    access_keys.handle_key_event(&KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
    for _ in 0..3 {
        access_keys.handle_key_event(&KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
    }
    access_keys.handle_key_event(&KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    access_keys.active_input_mut().unwrap().paste("bedrock-api");
    assert_eq!(
        access_keys.active_input_mut().unwrap().value().as_deref(),
        Some("bedrock-api-key")
    );
    access_keys.handle_key_event(&KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
    let visible = render_visible(&access_keys);
    insta::assert_snapshot!(visible, @"
    > 设置 Amazon Bedrock

      输入 Amazon Bedrock API 密钥。

      Bedrock API 密钥：••••••••••••••y

      按 enter 继续
      按 esc 返回
    ");
    assert!(!visible.contains("bedrock-api-key"));
    access_keys.handle_key_event(&KeyEvent::new(KeyCode::Char('z'), KeyModifiers::NONE));
    assert!(render_visible(&access_keys).contains("Bedrock API 密钥：•••••••••••••••z"));

    access_keys.view = BedrockView::ProfileEntry("engineering".into());
    insta::assert_snapshot!(render_visible(&access_keys), @"
    > 设置 Amazon Bedrock

      输入 AWS 配置名称。

      AWS 配置：engineering

      按 enter 继续
      按 esc 返回
    ");

    access_keys.enter_region(BedrockCredential::Environment, "us-west-1");
    insta::assert_snapshot!(render_visible(&access_keys), @"
    > 设置 Amazon Bedrock

      输入 Amazon Bedrock 使用的 AWS 区域。

      AWS 区域：us-west-1

      按 enter 继续
      按 esc 返回
    ");

    access_keys.view = BedrockView::EnvironmentInstructions;
    insta::assert_snapshot!(render_visible(&access_keys), @"
    > 设置 Amazon Bedrock

      导出 AWS 凭据，然后在该 shell 中运行 `codex --no-daemon`。

      设置指南：https://learn.chatgpt.com/docs/amazon-bedrock

    > 1. 选择其他登录方式


      按 enter 继续
      按 esc 返回
    ");

    for view in [
        BedrockView::ProfileEntry(ProviderInput::default()),
        BedrockView::ApiKeyEntry(ProviderInput::default()),
        BedrockView::RegionEntry {
            credential: BedrockCredential::Environment,
            value: ProviderInput::default(),
        },
        BedrockView::AccessKeyEntry {
            values: Default::default(),
            selected_field: 0,
        },
    ] {
        access_keys.view = view;
        assert!(access_keys.is_text_entry_active());
    }

    for credential in [
        BedrockCredential::Profile("engineering".to_string()),
        BedrockCredential::Environment,
        BedrockCredential::AccessKeys {
            access_key_id: "AKIAEXAMPLE".to_string(),
            secret_access_key: "secret-value".to_string(),
            session_token: None,
        },
        BedrockCredential::ApiKey("bedrock-api-key".to_string()),
    ] {
        access_keys.enter_region(credential, "us-west-1");
        assert!(matches!(
            &access_keys.view,
            BedrockView::RegionEntry { value, .. } if value.value().as_deref() == Some("us-west-1")
        ));
    }
}
