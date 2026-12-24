use clap::CommandFactory;
use gitea_cli::cli::{Cli, PlannedCommand, ResultFilter, plan_command};
use std::fs;
use tempfile::tempdir;

fn render_help(mut command: clap::Command) -> String {
    let mut output = Vec::new();
    command.write_long_help(&mut output).unwrap();
    String::from_utf8(output).unwrap()
}

fn find_subcommand<'a>(command: &'a mut clap::Command, name: &str) -> &'a mut clap::Command {
    command.find_subcommand_mut(name).unwrap()
}

fn help_has_command_description(help: &str, command: &str, description: &str) -> bool {
    help.lines()
        .any(|line| line.contains(command) && line.contains(description))
}

#[test]
fn issue_get_maps_to_issue_read() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "--json",
        "issues",
        "get",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_read",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "method": "get"
            })
        )
    );
}

#[test]
fn root_help_includes_fields_flag() {
    let help = render_help(Cli::command());

    assert!(help.contains("--fields"));
    assert!(help.contains("仅在 JSON 输出中保留指定字段"));
    assert!(help.contains("--config"));
    assert!(help.contains("--profile"));
}

#[test]
fn config_path_maps_to_config_path() {
    let cli = Cli::try_parse_from(["gitea-cli", "config", "path"]).unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(planned, PlannedCommand::ConfigPath);
}

#[test]
fn config_init_maps_to_config_init() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "config",
        "init",
        "--profile",
        "default",
        "--host",
        "https://gitea.example.com/",
        "--force",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::ConfigInit {
            host: "https://gitea.example.com/".to_string(),
            force: true
        }
    );
    assert_eq!(cli.profile.as_deref(), Some("default"));
}

#[test]
fn config_show_maps_to_config_show() {
    let cli = Cli::try_parse_from(["gitea-cli", "config", "show"]).unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(planned, PlannedCommand::ConfigShow);
}

#[test]
fn config_validate_maps_to_config_validate() {
    let cli = Cli::try_parse_from(["gitea-cli", "config", "validate"]).unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(planned, PlannedCommand::ConfigValidate);
}

#[test]
fn actions_log_preview_maps_to_actions_run_read() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "actions",
        "log-preview",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--job-id",
        "456",
        "--tail-lines",
        "20",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "actions_run_read",
            serde_json::json!({
                "method": "get_job_log_preview",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "job_id": 456,
                "tail_lines": 20
            })
        )
    );
}

#[test]
fn actions_dispatch_maps_to_actions_run_write_dispatch_workflow() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "actions",
        "dispatch",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--workflow-id",
        "release.yml",
        "--ref",
        "main",
        "--inputs",
        "{\"env\":\"prod\"}",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "actions_run_write",
            serde_json::json!({
                "method": "dispatch_workflow",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "workflow_id": "release.yml",
                "ref": "main",
                "inputs": {
                    "env": "prod"
                }
            })
        )
    );
}

#[test]
fn actions_dispatch_accepts_inputs_from_json_file() {
    let dir = tempdir().unwrap();
    let inputs_path = dir.path().join("inputs.json");
    fs::write(&inputs_path, "{\"env\":\"prod\",\"dry_run\":true}").unwrap();

    let cli = Cli::try_parse_from([
        "gitea-cli",
        "actions",
        "dispatch",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--workflow-id",
        "release.yml",
        "--ref",
        "main",
        "--inputs",
        &format!("@{}", inputs_path.display()),
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "actions_run_write",
            serde_json::json!({
                "method": "dispatch_workflow",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "workflow_id": "release.yml",
                "ref": "main",
                "inputs": {
                    "env": "prod",
                    "dry_run": true
                }
            })
        )
    );
}

#[test]
fn actions_dispatch_rejects_non_object_inputs() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "actions",
        "dispatch",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--workflow-id",
        "release.yml",
        "--ref",
        "main",
        "--inputs",
        "[1,2,3]",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("JSON 对象"));
}

#[test]
fn actions_cancel_maps_to_actions_run_write_cancel_run() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "actions",
        "cancel",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--run-id",
        "456",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "actions_run_write",
            serde_json::json!({
                "method": "cancel_run",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "run_id": 456
            })
        )
    );
}

#[test]
fn actions_rerun_maps_to_actions_run_write_rerun_run() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "actions",
        "rerun",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--run-id",
        "456",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "actions_run_write",
            serde_json::json!({
                "method": "rerun_run",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "run_id": 456
            })
        )
    );
}

#[test]
fn repos_list_with_owner_uses_org_repos() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "list",
        "--owner",
        "XINTUKJ",
        "--page",
        "2",
        "--page-size",
        "50",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "repo_read",
            serde_json::json!({
                "method": "list_org_repos",
                "org": "XINTUKJ",
                "page": 2,
                "per_page": 50
            })
        )
    );
}

#[test]
fn repos_branch_create_maps_to_branch_write_create() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "branch-create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--branch",
        "feature/new-command",
        "--from",
        "main",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "branch_write",
            serde_json::json!({
                "method": "create",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "branch": "feature/new-command",
                "old_branch": "main"
            })
        )
    );
}

#[test]
fn repos_branch_rename_maps_to_branch_write_rename() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "branch-rename",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--branch",
        "feature/old-name",
        "--new-name",
        "feature/new-name",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "branch_write",
            serde_json::json!({
                "method": "rename",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "branch": "feature/old-name",
                "new_name": "feature/new-name"
            })
        )
    );
}

#[test]
fn repos_dir_maps_to_get_dir_contents() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "dir",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--ref",
        "develop",
        "--path",
        "docs",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "get_dir_contents",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "ref": "develop",
                "path": "docs"
            })
        )
    );
}

#[test]
fn repos_dir_defaults_to_repo_root() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "dir",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "get_dir_contents",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "ref": "main",
                "path": "/"
            })
        )
    );
}

#[test]
fn repos_file_maps_to_get_file_contents_with_lines() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "file",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--path",
        "README.md",
        "--ref",
        "main",
        "--with-lines",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "get_file_contents",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "ref": "main",
                "path": "README.md",
                "with_lines": true
            })
        )
    );
}

#[test]
fn repos_file_create_maps_inline_content() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "file-create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--path",
        "docs/guide.md",
        "--branch",
        "main",
        "--message",
        "create guide",
        "--content",
        "# guide",
        "--new-branch",
        "feature/add-guide",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "create_or_update_file",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "branch_name": "main",
                "path": "docs/guide.md",
                "content": "# guide",
                "message": "create guide",
                "new_branch_name": "feature/add-guide"
            })
        )
    );
}

#[test]
fn repos_file_create_reads_content_file() {
    let temp = tempfile::NamedTempFile::new().unwrap();
    fs::write(temp.path(), "# from file").unwrap();

    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "file-create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--path",
        "docs/guide.md",
        "--branch",
        "main",
        "--message",
        "create guide",
        "--content-file",
        temp.path().to_str().unwrap(),
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "create_or_update_file",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "branch_name": "main",
                "path": "docs/guide.md",
                "content": "# from file",
                "message": "create guide"
            })
        )
    );
}

#[test]
fn repos_file_create_requires_content_input() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "file-create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--path",
        "docs/guide.md",
        "--branch",
        "main",
        "--message",
        "create guide",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--content"));
}

#[test]
fn repos_file_update_requires_sha() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "file-update",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--path",
        "docs/guide.md",
        "--branch",
        "main",
        "--message",
        "update guide",
        "--content",
        "# guide",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--sha"));
}

#[test]
fn repos_file_update_maps_to_create_or_update_file() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "file-update",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--path",
        "docs/guide.md",
        "--branch",
        "main",
        "--sha",
        "abc123",
        "--message",
        "update guide",
        "--content",
        "# guide v2",
        "--new-branch",
        "feature/update-guide",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "create_or_update_file",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "branch_name": "main",
                "path": "docs/guide.md",
                "content": "# guide v2",
                "message": "update guide",
                "sha": "abc123",
                "new_branch_name": "feature/update-guide"
            })
        )
    );
}

#[test]
fn repos_branch_delete_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "branch-delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--branch",
        "feature/new-command",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn repos_file_delete_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "file-delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--path",
        "docs/guide.md",
        "--branch",
        "main",
        "--sha",
        "abc123",
        "--message",
        "delete guide",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn repos_file_delete_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "file-delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--path",
        "docs/guide.md",
        "--branch",
        "main",
        "--sha",
        "abc123",
        "--message",
        "delete guide",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "delete_file",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "branch_name": "main",
                "path": "docs/guide.md",
                "sha": "abc123",
                "message": "delete guide"
            })
        )
    );
}

#[test]
fn repos_branch_delete_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "repos",
        "branch-delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--branch",
        "feature/new-command",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "branch_write",
            serde_json::json!({
                "method": "delete",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "branch": "feature/new-command"
            })
        )
    );
}

#[test]
fn resolve_issue_url_extracts_coordinates() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "resolve",
        "issue",
        "https://code.example.com/XINTUKJ/simba-ehr-frontend/issues/524",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::resolve(serde_json::json!({
            "owner": "XINTUKJ",
            "repo": "simba-ehr-frontend",
            "index": 524
        }))
    );
}

#[test]
fn releases_latest_maps_to_release_read_get_latest() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "releases",
        "latest",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "release_read",
            serde_json::json!({
                "method": "get_latest",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend"
            })
        )
    );
}

#[test]
fn releases_list_maps_to_release_read_list() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "releases",
        "list",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--page",
        "3",
        "--page-size",
        "25",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "release_read",
            serde_json::json!({
                "method": "list",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "page": 3,
                "per_page": 25
            })
        )
    );
}

#[test]
fn releases_get_maps_to_release_read_get() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "releases",
        "get",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "12",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "release_read",
            serde_json::json!({
                "method": "get",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "id": 12
            })
        )
    );
}

#[test]
fn releases_create_maps_to_release_write_create() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "releases",
        "create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--tag",
        "v0.0.7",
        "--title",
        "v0.0.7",
        "--target",
        "main",
        "--body",
        "release notes",
        "--draft",
        "--pre-release",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "release_write",
            serde_json::json!({
                "method": "create",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "tag_name": "v0.0.7",
                "title": "v0.0.7",
                "target": "main",
                "body": "release notes",
                "is_draft": true,
                "is_pre_release": true
            })
        )
    );
}

#[test]
fn releases_delete_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "releases",
        "delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "12",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn releases_delete_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "releases",
        "delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "12",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "release_write",
            serde_json::json!({
                "method": "delete",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "id": 12
            })
        )
    );
}

#[test]
fn tags_get_maps_to_tag_read_get() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "tags",
        "get",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--tag",
        "v0.0.2",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "tag_read",
            serde_json::json!({
                "method": "get",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "tag_name": "v0.0.2"
            })
        )
    );
}

#[test]
fn tags_create_maps_to_tag_write_create() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "tags",
        "create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--tag",
        "v0.0.7",
        "--target",
        "main",
        "--message",
        "annotated tag",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "tag_write",
            serde_json::json!({
                "method": "create",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "tag_name": "v0.0.7",
                "target": "main",
                "message": "annotated tag"
            })
        )
    );
}

#[test]
fn tags_delete_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "tags",
        "delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--tag",
        "v0.0.7",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn tags_delete_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "tags",
        "delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--tag",
        "v0.0.7",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "tag_write",
            serde_json::json!({
                "method": "delete",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "tag_name": "v0.0.7"
            })
        )
    );
}

#[test]
fn tags_list_maps_to_tag_read_list() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "tags",
        "list",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--page",
        "2",
        "--page-size",
        "30",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "tag_read",
            serde_json::json!({
                "method": "list",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "page": 2,
                "per_page": 30
            })
        )
    );
}

#[test]
fn commits_list_maps_to_commit_read_list() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "commits",
        "list",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--sha",
        "main",
        "--path",
        "src/app.rs",
        "--page",
        "2",
        "--page-size",
        "40",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "commit_read",
            serde_json::json!({
                "method": "list",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "sha": "main",
                "path": "src/app.rs",
                "page": 2,
                "per_page": 40
            })
        )
    );
}

#[test]
fn commits_get_maps_to_commit_read_get() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "commits",
        "get",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--sha",
        "abcdef123456",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "commit_read",
            serde_json::json!({
                "method": "get",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "sha": "abcdef123456"
            })
        )
    );
}

#[test]
fn pulls_create_maps_to_pull_request_write_create() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--head",
        "feature/pr-write",
        "--base",
        "main",
        "--title",
        "Add write commands",
        "--body",
        "details",
        "--label-id",
        "3",
        "--label-id",
        "5",
        "--draft",
        "--deadline",
        "2026-04-30T12:00:00Z",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_write",
            serde_json::json!({
                "method": "create",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "head": "feature/pr-write",
                "base": "main",
                "title": "Add write commands",
                "body": "details",
                "labels": [3, 5],
                "draft": true,
                "deadline": "2026-04-30T12:00:00Z"
            })
        )
    );
}

#[test]
fn pulls_update_maps_to_pull_request_write_update() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "update",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--title",
        "Updated title",
        "--state",
        "closed",
        "--base",
        "release/0.0.7",
        "--assignee",
        "fanbuz",
        "--label-id",
        "4",
        "--milestone",
        "7",
        "--deadline",
        "2026-04-30T12:00:00Z",
        "--remove-deadline",
        "--allow-maintainer-edit",
        "false",
        "--draft",
        "true",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_write",
            serde_json::json!({
                "method": "update",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "title": "Updated title",
                "state": "closed",
                "base": "release/0.0.7",
                "assignee": "fanbuz",
                "labels": [4],
                "milestone": 7,
                "deadline": "2026-04-30T12:00:00Z",
                "remove_deadline": true,
                "allow_maintainer_edit": false,
                "draft": true
            })
        )
    );
}

#[test]
fn pulls_merge_maps_to_pull_request_write_merge() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "merge",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--merge-style",
        "squash",
        "--title",
        "Merge PR",
        "--message",
        "merge details",
        "--delete-branch",
        "--force-merge",
        "--merge-when-checks-succeed",
        "--head-commit-id",
        "abcdef123456",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_write",
            serde_json::json!({
                "method": "merge",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "merge_style": "squash",
                "title": "Merge PR",
                "message": "merge details",
                "delete_branch": true,
                "force_merge": true,
                "merge_when_checks_succeed": true,
                "head_commit_id": "abcdef123456"
            })
        )
    );
}

#[test]
fn pulls_reviews_maps_to_pull_request_read_get_reviews() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "reviews",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_read",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "method": "get_reviews"
            })
        )
    );
}

#[test]
fn pulls_review_get_maps_to_pull_request_read_get_review() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-get",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--review-id",
        "7",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_read",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "review_id": 7,
                "method": "get_review"
            })
        )
    );
}

#[test]
fn top_level_help_includes_command_descriptions() {
    let help = render_help(Cli::command());

    assert!(help_has_command_description(
        &help,
        "doctor",
        "检查 gitea-cli 与底层 Gitea MCP 配置是否可用"
    ));
    assert!(help_has_command_description(
        &help,
        "issues",
        "管理 issue、评论、labels 与 time tracking"
    ));
    assert!(help_has_command_description(
        &help,
        "releases",
        "查询和管理仓库 release"
    ));
    assert!(help_has_command_description(
        &help,
        "tags",
        "查询和管理仓库 tag"
    ));
}

#[test]
fn top_level_help_includes_current_version() {
    let help = render_help(Cli::command());

    assert!(help.contains(&format!("当前版本: {}", env!("CARGO_PKG_VERSION"))));
}

#[test]
fn issues_help_includes_subcommand_descriptions() {
    let mut root = Cli::command();
    let issues_help = render_help(find_subcommand(&mut root, "issues").clone());

    assert!(help_has_command_description(
        &issues_help,
        "list",
        "列出仓库 issue 列表"
    ));
    assert!(help_has_command_description(
        &issues_help,
        "get",
        "读取单个 issue 详情"
    ));
    assert!(help_has_command_description(
        &issues_help,
        "comments",
        "读取单个 issue 的评论列表"
    ));
    assert!(help_has_command_description(
        &issues_help,
        "search",
        "按关键词跨仓库搜索 issue 或 pull request"
    ));
}

#[test]
fn issues_comments_help_includes_comment_filter_option() {
    let mut root = Cli::command();
    let issues = find_subcommand(&mut root, "issues");
    let comments_help = render_help(find_subcommand(issues, "comments").clone());

    assert!(comments_help.contains("--comment-id <COMMENT_IDS>"));
    assert!(comments_help.contains("评论 ID，可重复传入"));
}

#[test]
fn issues_list_help_includes_option_descriptions() {
    let mut root = Cli::command();
    let issues = find_subcommand(&mut root, "issues");
    let issues_list_help = render_help(find_subcommand(issues, "list").clone());

    assert!(issues_list_help.contains("--owner <OWNER>"));
    assert!(issues_list_help.contains("Gitea 仓库所属 owner 或组织"));
    assert!(issues_list_help.contains("--repo <REPO>"));
    assert!(issues_list_help.contains("Gitea 仓库名"));
    assert!(issues_list_help.contains("--state <STATE>"));
    assert!(issues_list_help.contains("Issue 状态过滤，默认 open"));
    assert!(issues_list_help.contains("--page-size <PAGE_SIZE>"));
    assert!(issues_list_help.contains("每页返回条数"));
}

#[test]
fn pulls_help_includes_write_subcommands() {
    let mut root = Cli::command();
    let pulls_help = render_help(find_subcommand(&mut root, "pulls").clone());

    assert!(help_has_command_description(
        &pulls_help,
        "create",
        "创建 pull request"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "update",
        "更新 pull request"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "merge",
        "合并 pull request"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "review-comments",
        "读取 pull request review 评论列表"
    ));
}

#[test]
fn pulls_review_comments_maps_to_pull_request_read_get_review_comments() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-comments",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--review-id",
        "7",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_read",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "review_id": 7,
                "method": "get_review_comments"
            })
        )
    );
}

#[test]
fn pulls_review_comments_maps_without_review_id() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-comments",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_read",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "method": "get_review_comments"
            })
        )
    );
}

#[test]
fn pulls_review_comments_maps_with_comment_id_filter() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-comments",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--review-id",
        "7",
        "--comment-id",
        "101",
        "--comment-id",
        "102",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::filtered_tool_call(
            "pull_request_read",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "review_id": 7,
                "method": "get_review_comments"
            }),
            ResultFilter::comment_ids(vec![101, 102]),
        )
    );
}

#[test]
fn pulls_review_comments_help_includes_filter_options() {
    let mut root = Cli::command();
    let pulls = find_subcommand(&mut root, "pulls");
    let comments_help = render_help(find_subcommand(pulls, "review-comments").clone());

    assert!(comments_help.contains("--review-id <REVIEW_ID>"));
    assert!(comments_help.contains("--comment-id <COMMENT_IDS>"));
    assert!(comments_help.contains("评论 ID，可重复传入"));
}

#[test]
fn pulls_review_comment_reply_maps_to_review_write() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-comment-reply",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--comment-id",
        "101",
        "--body",
        "fixed in the latest commit",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_review_write",
            serde_json::json!({
                "method": "reply_comment",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "comment_id": 101,
                "body": "fixed in the latest commit"
            })
        )
    );
}

#[test]
fn pulls_review_thread_resolve_maps_to_review_write() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-thread-resolve",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--comment-id",
        "101",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_review_write",
            serde_json::json!({
                "method": "resolve_thread",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "comment_id": 101
            })
        )
    );
}

#[test]
fn pulls_review_thread_unresolve_maps_to_review_write() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-thread-unresolve",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--comment-id",
        "101",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_review_write",
            serde_json::json!({
                "method": "unresolve_thread",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "comment_id": 101
            })
        )
    );
}

#[test]
fn pulls_help_includes_review_subcommands() {
    let mut root = Cli::command();
    let pulls_help = render_help(find_subcommand(&mut root, "pulls").clone());

    assert!(help_has_command_description(
        &pulls_help,
        "reviews",
        "读取 pull request review 列表"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "review-get",
        "读取单个 pull request review"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "reviewers-add",
        "为 pull request 添加 reviewer"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "reviewers-remove",
        "为 pull request 移除 reviewer"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "review-create",
        "创建 pull request review"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "review-submit",
        "提交 pull request review"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "review-delete",
        "删除 pull request review"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "review-dismiss",
        "撤销 pull request review"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "review-comment-reply",
        "回复 pull request review 评论"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "review-thread-resolve",
        "将 pull request review 评论线程标记为 resolved"
    ));
    assert!(help_has_command_description(
        &pulls_help,
        "review-thread-unresolve",
        "将 pull request review 评论线程恢复为 unresolved"
    ));
}

#[test]
fn pulls_review_submit_help_includes_state_options() {
    let mut root = Cli::command();
    let pulls = find_subcommand(&mut root, "pulls");
    let submit_help = render_help(find_subcommand(pulls, "review-submit").clone());

    assert!(submit_help.contains("--state <STATE>"));
    assert!(submit_help.contains("approved"));
    assert!(submit_help.contains("request-changes"));
    assert!(submit_help.contains("comment"));
}

#[test]
fn pulls_review_delete_help_mentions_yes_guard() {
    let mut root = Cli::command();
    let pulls = find_subcommand(&mut root, "pulls");
    let delete_help = render_help(find_subcommand(pulls, "review-delete").clone());

    assert!(delete_help.contains("--yes"));
    assert!(delete_help.contains("确认执行危险操作"));
}

#[test]
fn pulls_reviewers_add_maps_to_pull_request_write_add_reviewers() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "reviewers-add",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--reviewer",
        "alice",
        "--reviewer",
        "bob",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_write",
            serde_json::json!({
                "method": "add_reviewers",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "reviewers": ["alice", "bob"]
            })
        )
    );
}

#[test]
fn pulls_reviewers_remove_maps_to_pull_request_write_remove_reviewers() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "reviewers-remove",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--reviewer",
        "alice",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_write",
            serde_json::json!({
                "method": "remove_reviewers",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "reviewers": ["alice"]
            })
        )
    );
}

#[test]
fn pulls_review_create_maps_to_pull_request_review_write_create() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--commit-id",
        "abcdef123456",
        "--body",
        "needs review",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_review_write",
            serde_json::json!({
                "method": "create",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "commit_id": "abcdef123456",
                "body": "needs review"
            })
        )
    );
}

#[test]
fn pulls_review_submit_maps_to_pull_request_review_write_submit() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-submit",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--review-id",
        "7",
        "--state",
        "approved",
        "--body",
        "looks good",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_review_write",
            serde_json::json!({
                "method": "submit",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "review_id": 7,
                "state": "APPROVED",
                "body": "looks good"
            })
        )
    );
}

#[test]
fn pulls_review_delete_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--review-id",
        "7",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn pulls_review_delete_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--review-id",
        "7",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_review_write",
            serde_json::json!({
                "method": "delete",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "review_id": 7
            })
        )
    );
}

#[test]
fn pulls_review_dismiss_maps_to_pull_request_review_write_dismiss() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "pulls",
        "review-dismiss",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "12",
        "--review-id",
        "7",
        "--message",
        "stale review",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "pull_request_review_write",
            serde_json::json!({
                "method": "dismiss",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "pull_number": 12,
                "review_id": 7,
                "message": "stale review"
            })
        )
    );
}

#[test]
fn releases_help_includes_write_subcommand_descriptions() {
    let mut root = Cli::command();
    let releases_help = render_help(find_subcommand(&mut root, "releases").clone());

    assert!(help_has_command_description(
        &releases_help,
        "create",
        "创建 release"
    ));
    assert!(help_has_command_description(
        &releases_help,
        "delete",
        "删除 release"
    ));
}

#[test]
fn releases_create_help_includes_option_descriptions() {
    let mut root = Cli::command();
    let releases = find_subcommand(&mut root, "releases");
    let create_help = render_help(find_subcommand(releases, "create").clone());

    assert!(create_help.contains("--tag <TAG_NAME>"));
    assert!(create_help.contains("Release 对应的 tag 名称"));
    assert!(create_help.contains("--target <TARGET_REF>"));
    assert!(create_help.contains("Release 指向的分支、tag 或 commit"));
    assert!(create_help.contains("--pre-release"));
    assert!(create_help.contains("创建 pre-release"));
}

#[test]
fn releases_delete_help_mentions_yes_guard() {
    let mut root = Cli::command();
    let releases = find_subcommand(&mut root, "releases");
    let delete_help = render_help(find_subcommand(releases, "delete").clone());

    assert!(delete_help.contains("--yes"));
    assert!(delete_help.contains("确认执行危险操作"));
}

#[test]
fn tags_help_includes_write_subcommand_descriptions() {
    let mut root = Cli::command();
    let tags_help = render_help(find_subcommand(&mut root, "tags").clone());

    assert!(help_has_command_description(
        &tags_help,
        "create",
        "创建 tag"
    ));
    assert!(help_has_command_description(
        &tags_help,
        "delete",
        "删除 tag"
    ));
}

#[test]
fn tags_create_help_includes_option_descriptions() {
    let mut root = Cli::command();
    let tags = find_subcommand(&mut root, "tags");
    let create_help = render_help(find_subcommand(tags, "create").clone());

    assert!(create_help.contains("--tag <TAG_NAME>"));
    assert!(create_help.contains("Tag 名称"));
    assert!(create_help.contains("--target <TARGET_REF>"));
    assert!(create_help.contains("Tag 指向的分支、tag 或 commit"));
    assert!(create_help.contains("--message <MESSAGE>"));
    assert!(create_help.contains("Annotated tag 消息"));
}

#[test]
fn tags_delete_help_mentions_yes_guard() {
    let mut root = Cli::command();
    let tags = find_subcommand(&mut root, "tags");
    let delete_help = render_help(find_subcommand(tags, "delete").clone());

    assert!(delete_help.contains("--yes"));
    assert!(delete_help.contains("确认执行危险操作"));
}

#[test]
fn issues_create_maps_to_issue_write_create() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--title",
        "need fix",
        "--body",
        "detail",
        "--assignee",
        "mashu",
        "--label-id",
        "3",
        "--milestone",
        "7",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_write",
            serde_json::json!({
                "method": "create",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "title": "need fix",
                "body": "detail",
                "assignees": ["mashu"],
                "labels": [3],
                "milestone": 7
            })
        )
    );
}

#[test]
fn issues_update_maps_to_issue_write_update() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "update",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--title",
        "new title",
        "--state",
        "closed",
        "--remove-deadline",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_write",
            serde_json::json!({
                "method": "update",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "title": "new title",
                "state": "closed",
                "remove_deadline": true
            })
        )
    );
}

#[test]
fn issues_comments_maps_to_issue_read_get_comments() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "comments",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_read",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "method": "get_comments"
            })
        )
    );
}

#[test]
fn issues_comments_maps_with_comment_id_filter() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "comments",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--comment-id",
        "88",
        "--comment-id",
        "99",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::filtered_tool_call(
            "issue_read",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "method": "get_comments"
            }),
            ResultFilter::comment_ids(vec![88, 99]),
        )
    );
}

#[test]
fn issues_comment_add_maps_to_issue_write_add_comment() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "comment-add",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--body",
        "follow up",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_write",
            serde_json::json!({
                "method": "add_comment",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "body": "follow up"
            })
        )
    );
}

#[test]
fn issues_comment_edit_maps_to_issue_write_update_comment() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "comment-edit",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--comment-id",
        "88",
        "--body",
        "edited body",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_write",
            serde_json::json!({
                "method": "update_comment",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "comment_id": 88,
                "body": "edited body"
            })
        )
    );
}

#[test]
fn issues_labels_maps_to_issue_read_get_labels() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "labels",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_read",
            serde_json::json!({
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "method": "get_labels"
            })
        )
    );
}

#[test]
fn issues_labels_add_maps_to_issue_write_add_labels() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "labels-add",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--label-id",
        "1",
        "--label-id",
        "2",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_write",
            serde_json::json!({
                "method": "add_labels",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "labels": [1, 2]
            })
        )
    );
}

#[test]
fn issues_label_remove_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "label-remove",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--label-id",
        "2",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn issues_label_remove_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "label-remove",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--label-id",
        "2",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_write",
            serde_json::json!({
                "method": "remove_label",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "label_id": 2
            })
        )
    );
}

#[test]
fn issues_labels_replace_maps_to_issue_write_replace_labels() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "labels-replace",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--label-id",
        "4",
        "--label-id",
        "5",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_write",
            serde_json::json!({
                "method": "replace_labels",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "labels": [4, 5]
            })
        )
    );
}

#[test]
fn issues_labels_clear_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "labels-clear",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn issues_labels_clear_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "labels-clear",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_write",
            serde_json::json!({
                "method": "clear_labels",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524
            })
        )
    );
}

#[test]
fn issues_time_list_maps_to_timetracking_read() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "time",
        "list",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "timetracking_read",
            serde_json::json!({
                "method": "list_issue_times",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "page": 1,
                "per_page": 30
            })
        )
    );
}

#[test]
fn issues_time_start_maps_to_timetracking_write_start_stopwatch() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "time",
        "start",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "timetracking_write",
            serde_json::json!({
                "method": "start_stopwatch",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524
            })
        )
    );
}

#[test]
fn issues_time_stop_maps_to_timetracking_write_stop_stopwatch() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "time",
        "stop",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "timetracking_write",
            serde_json::json!({
                "method": "stop_stopwatch",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524
            })
        )
    );
}

#[test]
fn issues_time_reset_stopwatch_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "time",
        "reset-stopwatch",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn issues_time_reset_stopwatch_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "time",
        "reset-stopwatch",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "timetracking_write",
            serde_json::json!({
                "method": "delete_stopwatch",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524
            })
        )
    );
}

#[test]
fn issues_time_add_maps_to_timetracking_write_add_time() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "time",
        "add",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--seconds",
        "120",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "timetracking_write",
            serde_json::json!({
                "method": "add_time",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "time": 120
            })
        )
    );
}

#[test]
fn issues_time_delete_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "time",
        "delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--id",
        "77",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn issues_time_delete_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "time",
        "delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--id",
        "77",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "timetracking_write",
            serde_json::json!({
                "method": "delete_time",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524,
                "id": 77
            })
        )
    );
}

#[test]
fn issues_help_includes_phase1_subcommand_descriptions() {
    let mut root = Cli::command();
    let issues_help = render_help(find_subcommand(&mut root, "issues").clone());

    assert!(help_has_command_description(
        &issues_help,
        "create",
        "创建 issue"
    ));
    assert!(help_has_command_description(
        &issues_help,
        "update",
        "更新 issue"
    ));
    assert!(help_has_command_description(
        &issues_help,
        "comment-add",
        "为 issue 添加评论"
    ));
    assert!(help_has_command_description(
        &issues_help,
        "comment-edit",
        "编辑 issue 评论"
    ));
    assert!(help_has_command_description(
        &issues_help,
        "labels",
        "读取 issue 当前 labels"
    ));
    assert!(help_has_command_description(
        &issues_help,
        "time",
        "读取或写入 issue time tracking"
    ));
}

#[test]
fn issues_time_help_includes_subcommand_descriptions() {
    let mut root = Cli::command();
    let issues = find_subcommand(&mut root, "issues");
    let time_help = render_help(find_subcommand(issues, "time").clone());

    assert!(time_help.contains("list             读取 issue time tracking 记录"));
    assert!(time_help.contains("start            启动 issue stopwatch"));
    assert!(time_help.contains("reset-stopwatch  清空 issue stopwatch"));
    assert!(time_help.contains("delete           删除一条 issue time 记录"));
}

#[test]
fn labels_repo_list_maps_to_label_read_list_repo_labels() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "repo-list",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--page",
        "2",
        "--page-size",
        "50",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "label_read",
            serde_json::json!({
                "method": "list_repo_labels",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "page": 2,
                "per_page": 50
            })
        )
    );
}

#[test]
fn labels_repo_get_maps_to_label_read_get_repo_label() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "repo-get",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "9",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "label_read",
            serde_json::json!({
                "method": "get_repo_label",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "id": 9
            })
        )
    );
}

#[test]
fn labels_repo_create_maps_to_label_write_create_repo_label() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "repo-create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--name",
        "bug",
        "--color",
        "#ff0000",
        "--description",
        "important",
        "--archived",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "label_write",
            serde_json::json!({
                "method": "create_repo_label",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "name": "bug",
                "color": "#ff0000",
                "description": "important",
                "is_archived": true
            })
        )
    );
}

#[test]
fn labels_repo_edit_maps_to_label_write_update_repo_label() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "repo-edit",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "9",
        "--name",
        "bugfix",
        "--color",
        "#00ff00",
        "--description",
        "updated",
        "--archived",
        "false",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "label_write",
            serde_json::json!({
                "method": "update_repo_label",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "id": 9,
                "name": "bugfix",
                "color": "#00ff00",
                "description": "updated",
                "is_archived": false
            })
        )
    );
}

#[test]
fn labels_repo_delete_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "repo-delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "9",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn labels_repo_delete_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "repo-delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "9",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "label_write",
            serde_json::json!({
                "method": "delete_repo_label",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "id": 9
            })
        )
    );
}

#[test]
fn labels_org_list_maps_to_label_read_list_org_labels() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "org-list",
        "--org",
        "XINTUKJ",
        "--page",
        "3",
        "--page-size",
        "20",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "label_read",
            serde_json::json!({
                "method": "list_org_labels",
                "org": "XINTUKJ",
                "page": 3,
                "per_page": 20
            })
        )
    );
}

#[test]
fn labels_org_create_maps_to_label_write_create_org_label() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "org-create",
        "--org",
        "XINTUKJ",
        "--name",
        "needs-review",
        "--color",
        "#123456",
        "--description",
        "org label",
        "--exclusive",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "label_write",
            serde_json::json!({
                "method": "create_org_label",
                "org": "XINTUKJ",
                "name": "needs-review",
                "color": "#123456",
                "description": "org label",
                "exclusive": true
            })
        )
    );
}

#[test]
fn labels_org_edit_maps_to_label_write_update_org_label() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "org-edit",
        "--org",
        "XINTUKJ",
        "--id",
        "12",
        "--name",
        "ready",
        "--color",
        "#654321",
        "--description",
        "updated org label",
        "--exclusive",
        "false",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "label_write",
            serde_json::json!({
                "method": "update_org_label",
                "org": "XINTUKJ",
                "id": 12,
                "name": "ready",
                "color": "#654321",
                "description": "updated org label",
                "exclusive": false
            })
        )
    );
}

#[test]
fn labels_org_delete_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "org-delete",
        "--org",
        "XINTUKJ",
        "--id",
        "12",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn labels_org_delete_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "labels",
        "org-delete",
        "--org",
        "XINTUKJ",
        "--id",
        "12",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "label_write",
            serde_json::json!({
                "method": "delete_org_label",
                "org": "XINTUKJ",
                "id": 12
            })
        )
    );
}

#[test]
fn milestones_list_maps_to_milestone_read_list() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "milestones",
        "list",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--state",
        "open",
        "--name",
        "v0",
        "--page",
        "2",
        "--page-size",
        "40",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "milestone_read",
            serde_json::json!({
                "method": "list",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "state": "open",
                "name": "v0",
                "page": 2,
                "per_page": 40
            })
        )
    );
}

#[test]
fn milestones_get_maps_to_milestone_read_get() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "milestones",
        "get",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "6",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "milestone_read",
            serde_json::json!({
                "method": "get",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "id": 6
            })
        )
    );
}

#[test]
fn milestones_create_maps_to_milestone_write_create() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "milestones",
        "create",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--title",
        "v0.0.6",
        "--description",
        "phase 2",
        "--due-on",
        "2026-04-30T00:00:00Z",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "milestone_write",
            serde_json::json!({
                "method": "create",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "title": "v0.0.6",
                "description": "phase 2",
                "due_on": "2026-04-30T00:00:00Z"
            })
        )
    );
}

#[test]
fn milestones_edit_maps_to_milestone_write_update() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "milestones",
        "edit",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "6",
        "--title",
        "v0.0.6-1",
        "--description",
        "updated phase 2",
        "--due-on",
        "2026-05-01T00:00:00Z",
        "--state",
        "closed",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "milestone_write",
            serde_json::json!({
                "method": "update",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "id": 6,
                "title": "v0.0.6-1",
                "description": "updated phase 2",
                "due_on": "2026-05-01T00:00:00Z",
                "state": "closed"
            })
        )
    );
}

#[test]
fn milestones_delete_requires_yes() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "milestones",
        "delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "6",
    ])
    .unwrap();

    let error = plan_command(&cli).unwrap_err();

    assert!(error.to_string().contains("--yes"));
}

#[test]
fn milestones_delete_maps_when_confirmed() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "milestones",
        "delete",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--id",
        "6",
        "--yes",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "milestone_write",
            serde_json::json!({
                "method": "delete",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "id": 6
            })
        )
    );
}

#[test]
fn top_level_help_includes_label_and_milestone_commands() {
    let help = render_help(Cli::command());

    assert!(help.contains("labels"));
    assert!(help.contains("milestones"));
}

#[test]
fn labels_help_includes_subcommand_descriptions() {
    let mut root = Cli::command();
    let labels_help = render_help(find_subcommand(&mut root, "labels").clone());

    assert!(help_has_command_description(
        &labels_help,
        "repo-list",
        "列出仓库 labels"
    ));
    assert!(help_has_command_description(
        &labels_help,
        "repo-create",
        "创建仓库 label"
    ));
    assert!(help_has_command_description(
        &labels_help,
        "org-list",
        "列出组织 labels"
    ));
    assert!(help_has_command_description(
        &labels_help,
        "org-delete",
        "删除组织 label"
    ));
}

#[test]
fn milestones_help_includes_subcommand_descriptions() {
    let mut root = Cli::command();
    let milestones_help = render_help(find_subcommand(&mut root, "milestones").clone());

    assert!(milestones_help.contains("list    列出仓库 milestones"));
    assert!(milestones_help.contains("get     读取单个 milestone"));
    assert!(milestones_help.contains("create  创建 milestone"));
    assert!(milestones_help.contains("delete  删除 milestone"));
}

#[test]
fn repos_help_includes_branch_write_subcommand_descriptions() {
    let mut root = Cli::command();
    let repos_help = render_help(find_subcommand(&mut root, "repos").clone());

    assert!(help_has_command_description(
        &repos_help,
        "branch-create",
        "创建仓库分支"
    ));
    assert!(help_has_command_description(
        &repos_help,
        "branch-rename",
        "重命名仓库分支"
    ));
    assert!(help_has_command_description(
        &repos_help,
        "branch-delete",
        "删除仓库分支"
    ));
    assert!(help_has_command_description(
        &repos_help,
        "dir",
        "读取指定目录内容"
    ));
    assert!(help_has_command_description(
        &repos_help,
        "file",
        "读取文件内容或列出目录"
    ));
    assert!(help_has_command_description(
        &repos_help,
        "file-create",
        "创建仓库文件"
    ));
    assert!(help_has_command_description(
        &repos_help,
        "file-update",
        "更新仓库文件"
    ));
    assert!(help_has_command_description(
        &repos_help,
        "file-delete",
        "删除仓库文件"
    ));
}

#[test]
fn actions_help_includes_write_subcommand_descriptions() {
    let mut root = Cli::command();
    let actions_help = render_help(find_subcommand(&mut root, "actions").clone());

    assert!(help_has_command_description(
        &actions_help,
        "dispatch",
        "触发 workflow 运行"
    ));
    assert!(help_has_command_description(
        &actions_help,
        "cancel",
        "取消指定 run"
    ));
    assert!(help_has_command_description(
        &actions_help,
        "rerun",
        "重跑指定 run"
    ));
}

#[test]
fn actions_job_maps_to_actions_run_read_get_job() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "actions",
        "job",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--job-id",
        "789",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "actions_run_read",
            serde_json::json!({
                "method": "get_job",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "job_id": 789
            })
        )
    );
}

#[test]
fn issue_attachments_list_maps_issue_scope() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "attachments",
        "list",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_read",
            serde_json::json!({
                "method": "get_attachments",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "issue_number": 524
            })
        )
    );
}

#[test]
fn issue_attachments_get_maps_comment_scope() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "attachments",
        "get",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--comment-id",
        "88",
        "--attachment-id",
        "7",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_read",
            serde_json::json!({
                "method": "get_attachment",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "comment_id": 88,
                "attachment_id": 7
            })
        )
    );
}

#[test]
fn issue_attachments_download_maps_uuid_and_output_path() {
    let cli = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "attachments",
        "download",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--attachment-uuid",
        "attachment-uuid",
        "--output-path",
        "/tmp/screenshot.png",
    ])
    .unwrap();

    let planned = plan_command(&cli).unwrap();

    assert_eq!(
        planned,
        PlannedCommand::tool_call(
            "issue_read",
            serde_json::json!({
                "method": "download_attachment",
                "owner": "XINTUKJ",
                "repo": "simba-ehr-frontend",
                "attachment_uuid": "attachment-uuid",
                "output_path": "/tmp/screenshot.png"
            })
        )
    );
}

#[test]
fn issue_attachments_require_exactly_one_scope_for_metadata() {
    let missing_scope = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "attachments",
        "list",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
    ])
    .unwrap();

    assert!(plan_command(&missing_scope).is_err());

    let conflicting_scope = Cli::try_parse_from([
        "gitea-cli",
        "issues",
        "attachments",
        "get",
        "--owner",
        "XINTUKJ",
        "--repo",
        "simba-ehr-frontend",
        "--index",
        "524",
        "--comment-id",
        "88",
        "--attachment-id",
        "7",
    ]);

    assert!(conflicting_scope.is_err());
}
