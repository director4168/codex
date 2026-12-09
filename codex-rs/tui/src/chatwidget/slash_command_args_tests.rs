// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
use super::*;
use pretty_assertions::assert_eq;

#[test]
fn parses_positional_values_switches_and_quoted_arguments() {
    let parsed = parse(
        "'team review' item --reviewer user --speed=fast --clear --no-colors -- --literal",
        &["--reviewer", "--speed"],
        &["--clear"],
        &["colors"],
    )
    .expect("valid command arguments");

    assert_eq!(
        parsed,
        ParsedCommandArgs {
            positionals: vec!["team review".into(), "item".into(), "--literal".into()],
            named: vec![
                NamedArgument {
                    name: "--reviewer".into(),
                    value: NamedArgumentValue::Value("user".into()),
                },
                NamedArgument {
                    name: "--speed".into(),
                    value: NamedArgumentValue::Value("fast".into()),
                },
                NamedArgument {
                    name: "--clear".into(),
                    value: NamedArgumentValue::Switch,
                },
                NamedArgument {
                    name: "--colors".into(),
                    value: NamedArgumentValue::Boolean { value: false },
                },
            ],
        }
    );
    assert_eq!(parsed.value("--reviewer"), Some("user"));
    assert!(parsed.has_switch("--clear"));
    assert_eq!(parsed.boolean("colors"), Some(false));
}

#[test]
fn rejects_invalid_named_arguments() {
    for (args, expected) in [
        ("--reviewer", "命令设置 `--reviewer` 需要一个值。"),
        ("--clear=yes", "命令设置 `--clear` 不接受值。"),
        ("--clear --clear", "命令设置 `--clear` 被重复提供。"),
        (
            "--colors --no-colors",
            "--colors 和 --no-colors 只能指定一个。",
        ),
        ("--unknown", "未知命令设置 `--unknown`。"),
        ("'unfinished", "命令参数无效。请检查引号。"),
    ] {
        assert_eq!(
            parse(args, &["--reviewer"], &["--clear"], &["colors"]),
            Err(expected.to_string())
        );
    }
}
