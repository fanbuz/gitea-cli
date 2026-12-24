use gitea_cli::cli::{Cli, PlannedCommand, plan_command};
use serde_json::{Value, json};
use std::fs;
use tempfile::tempdir;

fn plan(line: &str, extra: &[&str]) -> anyhow::Result<PlannedCommand> {
    let args = std::iter::once("gitea-cli")
        .chain(line.split_whitespace())
        .chain(["--owner", "o", "--repo", "r"])
        .chain(extra.iter().copied());
    plan_command(&Cli::try_parse_from(args)?)
}

fn check(line: &str, tool: &str, mut expected: Value) {
    expected["owner"] = json!("o");
    expected["repo"] = json!("r");
    assert_eq!(
        plan(line, &[]).unwrap(),
        PlannedCommand::tool_call(tool, expected),
        "{line}"
    );
}

#[test]
fn repository_settings_and_protections() {
    check("repos get", "repo_read", json!({"method":"get"}));
    check(
        "repos branch-get --branch main",
        "branch_read",
        json!({"method":"get","branch":"main"}),
    );
    check(
        "repos branch-protections",
        "repo_read",
        json!({"method":"list_branch_protections"}),
    );
    check(
        "repos branch-protection-get --rule-name release/*",
        "repo_read",
        json!({"method":"get_branch_protection","rule_name":"release/*"}),
    );
    check(
        "repos branch-protection-create --rule-name main",
        "repo_write",
        json!({"method":"create_branch_protection","rule_name":"main"}),
    );
    for action in ["create", "update"] {
        check(
            &format!(
                r#"repos branch-protection-{action} --rule-name main --options {{"enable_push":false}}"#
            ),
            "repo_write",
            json!({"method":format!("{action}_branch_protection"),"rule_name":"main","options":{"enable_push":false}}),
        );
    }
    check(
        "repos update --clear-topics",
        "repo_write",
        json!({"method":"update","topics":[]}),
    );
    let dir = tempdir().unwrap();
    let path = dir.path().join("settings file.json");
    fs::write(&path, r#"{"private":false}"#).unwrap();
    assert_eq!(
        plan(
            "repos update --topic one --topic two",
            &["--options", &format!("@{}", path.display())]
        )
        .unwrap(),
        PlannedCommand::tool_call(
            "repo_write",
            json!({"owner":"o","repo":"r","method":"update","options":{"private":false},"topics":["one","two"]})
        )
    );
}

#[test]
fn release_fields_and_assets() {
    check(
        "releases get-by-tag --tag v2",
        "release_read",
        json!({"method":"get_by_tag","tag":"v2"}),
    );
    check(
        "releases update --id 7 --draft false",
        "release_write",
        json!({"method":"update","id":7,"is_draft":false}),
    );
    check(
        "releases update --id 7 --tag v2 --target main --body B --title T --draft true --pre-release false",
        "release_write",
        json!({"method":"update","id":7,"tag_name":"v2","target":"main","body":"B","title":"T","is_draft":true,"is_pre_release":false}),
    );
    check(
        "releases assets list --id 7",
        "release_read",
        json!({"method":"list_assets","id":7}),
    );
    check(
        "releases assets list --id 7 --page 2 --page-size 8",
        "release_read",
        json!({"method":"list_assets","id":7,"page":2,"per_page":8}),
    );
    check(
        "releases assets get --id 7 --attachment-id 8",
        "release_read",
        json!({"method":"get_asset","id":7,"attachment_id":8}),
    );
    check(
        "releases assets download --id 7 --attachment-id 8 --output-path f",
        "release_read",
        json!({"method":"download_asset","id":7,"attachment_id":8,"output_path":"f"}),
    );
}

#[test]
fn deletes_require_confirmation() {
    for (line, tool, params) in [
        (
            "repos branch-protection-delete --rule-name main",
            "repo_write",
            json!({"method":"delete_branch_protection","rule_name":"main"}),
        ),
        (
            "releases assets delete --id 7 --attachment-id 8",
            "release_write",
            json!({"method":"delete_asset","id":7,"attachment_id":8}),
        ),
        (
            "issues attachments delete --index 2 --attachment-id 8",
            "issue_write",
            json!({"method":"delete_attachment","issue_number":2,"attachment_id":8}),
        ),
        (
            "issues attachments delete --comment-id 3 --attachment-id 8",
            "issue_write",
            json!({"method":"delete_attachment","comment_id":3,"attachment_id":8}),
        ),
        (
            "issues comment-delete --comment-id 3",
            "issue_write",
            json!({"method":"delete_comment","comment_id":3}),
        ),
        (
            "actions run-delete --run-id 4",
            "actions_run_write",
            json!({"method":"delete_run","run_id":4}),
        ),
    ] {
        assert!(plan(line, &[]).unwrap_err().to_string().contains("--yes"));
        check(&format!("{line} --yes"), tool, params);
    }
}

#[test]
fn uploads_handle_binary_empty_and_invalid_files() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("中文 file.bin");
    let path = file.to_str().unwrap();
    let line = "issues attachments upload --index 2";
    for bad in [path, dir.path().to_str().unwrap()] {
        assert!(
            plan(line, &["--file", bad])
                .unwrap_err()
                .to_string()
                .contains(bad)
        );
    }
    fs::write(&file, [0, 255, 128]).unwrap();
    for (cmd, key) in [
        (line, "issue_number"),
        ("issues attachments upload --comment-id 2", "comment_id"),
    ] {
        assert_eq!(
            plan(cmd, &["--file", path]).unwrap(),
            PlannedCommand::tool_call(
                "issue_write",
                json!({"method":"add_attachment","owner":"o","repo":"r",key:2,"name":"中文 file.bin","content":"AP+A"})
            )
        );
    }
    fs::write(&file, []).unwrap();
    assert_eq!(
        plan(
            "releases assets upload --id 3",
            &["--file", path, "--name", "renamed"]
        )
        .unwrap(),
        PlannedCommand::tool_call(
            "release_write",
            json!({"method":"upload_asset","owner":"o","repo":"r","id":3,"name":"renamed","content":""})
        )
    );
    // Base64 后超过服务端 16 MiB 单条消息上限的文件，在读取内容前就给出原因。
    fs::File::create(&file)
        .unwrap()
        .set_len(12 * 1024 * 1024 + 1)
        .unwrap();
    let error = plan("releases assets upload --id 3", &["--file", path]).unwrap_err();
    assert!(error.to_string().contains("12 MiB"));
}

#[test]
fn mixed_label_types_are_preserved() {
    check(
        "issues labels-add --index 2 --label bug",
        "issue_write",
        json!({"method":"add_labels","issue_number":2,"labels":["bug"]}),
    );
    check(
        "issues labels-replace --index 2 --label 123",
        "issue_write",
        json!({"method":"replace_labels","issue_number":2,"labels":["123"]}),
    );
    for cmd in [
        "issues create --title t",
        "issues update --index 2",
        "issues labels-add --index 2",
        "issues labels-replace --index 2",
        "pulls create --title t --head a --base b",
        "pulls update --index 2",
    ] {
        let PlannedCommand::ToolCall { params, .. } = plan(
            cmd,
            &["--label", "123", "--label-id", "42", "--label", "bug"],
        )
        .unwrap() else {
            panic!()
        };
        assert_eq!(params["labels"], json!([42, "123", "bug"]), "{cmd}");
    }
    check(
        "issues label-remove --index 2 --label 123 --yes",
        "issue_write",
        json!({"method":"remove_label","issue_number":2,"label_id":"123"}),
    );
}

#[test]
fn log_filters_diff_and_wait() {
    check(
        "actions log-preview --job-id 2 --pattern FAIL --offset 10 --context-lines 0",
        "actions_run_read",
        json!({"method":"get_job_log_preview","job_id":2,"pattern":"FAIL","context_lines":0,"offset":10}),
    );
    check(
        "actions log-preview --job-id 2 --offset 0 --tail-lines 0 --max-bytes 0",
        "actions_run_read",
        json!({"method":"get_job_log_preview","job_id":2,"offset":0,"tail_lines":0,"max_bytes":0}),
    );
    check(
        "pulls diff --index 3 --path dir/f",
        "pull_request_read",
        json!({"method":"get_diff","pull_number":3,"path":"dir/f"}),
    );
    for n in [0, 45] {
        check(
            &format!("commits status --ref main --wait-seconds {n}"),
            "commit_read",
            json!({"method":"get_status","ref":"main","wait_seconds":n}),
        );
    }
}

#[test]
fn invalid_combinations_fail_before_starting_mcp() {
    for line in [
        "repos update",
        "repos update --options {}",
        "repos update --options []",
        "repos update --topic a --clear-topics",
        "repos branch-protection-update --rule-name b",
        "repos branch-protection-update --rule-name b --options {}",
        "repos branch-protection-create --rule-name b --options null",
        "releases update --id 1",
        "releases update --id 1 --draft bad",
        "issues attachments upload --file Cargo.toml",
        "issues attachments delete --attachment-id 1 --yes",
        "issues attachments upload --index 2 --comment-id 3 --file Cargo.toml",
        "issues labels-replace --index 1",
        "issues labels-add --index 1",
        "issues label-remove --index 1 --yes",
        "issues label-remove --index 1 --label a --label-id 1 --yes",
        "commits status --ref main --wait-seconds 46",
        "actions log-preview --job-id 2 --context-lines 3",
    ] {
        assert!(plan(line, &[]).is_err(), "{line}");
    }
    assert!(plan("releases update --id 1", &["--body", ""]).is_err());
}

// 使用本地标准输入输出模拟 MCP，不依赖网络、用户配置或已安装的服务端。
#[cfg(unix)]
mod diagnostics {
    use super::*;
    use std::process::Command;
    fn run(args: &[&str], tools: &[&str]) -> Value {
        let dir = tempdir().unwrap();
        let config = dir.path().join("config.toml");
        let script = dir.path().join("server.sh");
        let list: Vec<_> = tools.iter().map(|name| json!({"name":name})).collect();
        fs::write(&script,format!(r#"while IFS= read -r line; do
case "$line" in
  *'"method":"initialize"'*) echo '{{"id":1,"result":{{}}}}' ;;
  *'"method":"tools/list"'*) echo '{{"id":2,"result":{{"tools":{}}}}}' ;;
  *'"method":"tools/call"'*'"name":"get_me"'*) echo '{{"id":3,"result":{{"content":[]}}}}' ;;
  *'"method":"tools/call"'*) echo '{{"id":2,"error":{{"code":-32602,"message":"unknown tool branch_read"}}}}' ;;
esac
done
"#,json!(list))).unwrap();
        fs::write(
            &config,
            format!(
                r#"version=1
active_profile="test"
[profiles.test]
host="http://127.0.0.1"
[profiles.test.mcp]
command="/bin/sh"
args=[{:?}]
[profiles.test.auth]
type="token_env"
token_env="CLI_TEST_AUTH"
"#,
                script
            ),
        )
        .unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_gitea-cli"))
            .env("CLI_TEST_AUTH", "test")
            .args(["--json", "--config"])
            .arg(config)
            .args(args)
            .output()
            .unwrap();
        serde_json::from_slice(&result.stdout).unwrap()
    }
    #[test]
    fn doctor_distinguishes_old_and_filtered_servers() {
        let old = run(&["doctor"], &["get_me", "list_branches"]);
        assert_eq!(old["auth"]["ok"], true);
        assert_eq!(old["ok"], false);
        assert!(old["issues"].to_string().contains("1.12.0+"));
        let filtered = run(&["doctor"], &["get_me", "repo_read"]);
        assert_eq!(filtered["ok"], true);
        assert_eq!(filtered["issues"], json!([]));
        assert!(filtered["warnings"].to_string().contains("branch_write"));
        assert!(!filtered["warnings"].to_string().contains("repo_read"));
        let scoped = run(&["doctor"], &["issue_read"]);
        assert_eq!(scoped["ok"], true);
        assert_eq!(scoped["auth"]["ok"], false);
        assert!(scoped["warnings"].to_string().contains("get_me"));
        let full = run(&["doctor"], gitea_cli::app::CLI_TOOLS);
        assert_eq!(full["ok"], true);
        assert_eq!(full["warnings"], json!([]));
    }
    #[test]
    fn only_high_level_calls_add_guidance() {
        let high = run(&["repos", "branches", "--owner", "o", "--repo", "r"], &[]);
        let raw = run(&["mcp", "call", "branch_read", "--params", "{}"], &[]);
        let error = raw["error"].as_str().unwrap();
        assert!(error.contains("unknown tool branch_read") && !error.contains("doctor"));
        let message = high["error"].as_str().unwrap();
        assert!(
            message.starts_with(error) && message.contains("doctor") && message.contains("版本")
        );
    }
}
