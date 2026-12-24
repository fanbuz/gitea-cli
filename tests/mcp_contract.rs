use clap::CommandFactory;
use gitea_cli::{
    app::CLI_TOOLS,
    cli::{Cli, PlannedCommand, plan_command},
};
use serde_json::Value;
use std::collections::BTreeSet;

fn leaves(command: &clap::Command, path: &str, out: &mut BTreeSet<String>) {
    if !command.has_subcommands() {
        out.insert(path.into());
    }
    for child in command.get_subcommands() {
        leaves(child, format!("{path} {}", child.get_name()).trim(), out);
    }
}

fn validate(schema: &Value, value: &Value, path: &str) {
    let valid = match schema["type"].as_str() {
        Some("object") => value.is_object(),
        Some("array") => value.is_array(),
        Some("boolean") => value.is_boolean(),
        Some("number") => value.is_number(),
        Some("string") => value.is_string(),
        other => panic!("{path}: 未知类型 {other:?}"),
    };
    assert!(valid, "{path}: {value} 不符合 {schema}");
    if let Some(choices) = schema["enum"].as_array() {
        assert!(
            choices.contains(value),
            "{path}: {value} 不在 {choices:?} 中"
        );
    }
    if let Some(items) = value.as_array() {
        for v in items {
            validate(&schema["items"], v, &format!("{path}[]"));
        }
    }
    if let Some(obj) = value.as_object() {
        for key in schema["required"].as_array().into_iter().flatten() {
            assert!(obj.contains_key(key.as_str().unwrap()), "{path} 缺少 {key}");
        }
        for (k, v) in obj {
            // 这两个对象由调用者传入任意 API 字段，服务端未限制内部键名。
            if matches!(path, "repo_write.options" | "actions_run_write.inputs")
                && schema["properties"]
                    .as_object()
                    .is_some_and(serde_json::Map::is_empty)
            {
                continue;
            }
            let field = &schema["properties"][k];
            assert!(!field.is_null(), "{path} 未定义 {k}");
            // 服务端将数字直接视为 ID，字符串优先匹配名称，数字 ID 不转字符串。
            if path == "issue_write" && k == "label_id" && v.is_u64() {
                continue;
            }
            if matches!(path, "issue_write" | "pull_request_write") && k == "labels" {
                assert!(v.is_array());
                for item in v.as_array().unwrap() {
                    if !item.is_u64() {
                        validate(&field["items"], item, "labels[]");
                    }
                }
                continue;
            }
            validate(field, v, &format!("{path}.{k}"));
        }
    }
}

#[test]
fn all_high_level_commands_match_mcp_schema() {
    let schemas: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/gitea-mcp-1.14.0-tools.json")).unwrap();
    let mut expected = BTreeSet::new();
    leaves(&Cli::command(), "", &mut expected);
    // 本地命令、诊断与工具发现不产生高层 ToolCall，原始透传由调用者指定契约。
    for name in [
        "doctor",
        "config path",
        "config init",
        "config show",
        "config validate",
        "tools list",
        "resolve repo",
        "resolve issue",
        "resolve pull",
        "mcp call",
    ] {
        assert!(expected.remove(name), "{name}");
    }
    let mut covered = BTreeSet::new();
    let mut tools = BTreeSet::new();
    for line in include_str!("fixtures/commands.txt").lines() {
        let cli = Cli::try_parse_from(std::iter::once("gitea-cli").chain(line.split_whitespace()))
            .unwrap_or_else(|e| panic!("{line}: {e}"));
        let PlannedCommand::ToolCall { tool, params, .. } =
            plan_command(&cli).unwrap_or_else(|e| panic!("{line}: {e}"))
        else {
            panic!("{line}")
        };
        let schema = schemas
            .iter()
            .find(|x| x["name"] == tool)
            .unwrap_or_else(|| panic!("{line}: {tool}"));
        validate(&schema["inputSchema"], &params, &tool);
        covered.insert(line.split(" --").next().unwrap().to_owned());
        tools.insert(tool);
    }
    assert_eq!(
        expected,
        covered,
        "缺少命令 {:?}",
        expected.difference(&covered)
    );
    assert_eq!(tools, CLI_TOOLS.iter().map(|s| s.to_string()).collect());
}
