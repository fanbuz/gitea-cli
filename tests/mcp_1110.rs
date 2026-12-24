use clap::CommandFactory;
use gitea_cli::cli::{Cli, PlannedCommand, plan_command};
use gitea_cli::output::{normalize_tool_result, select_fields};
use serde_json::{Value, json};

fn plan(args: &[&str]) -> anyhow::Result<PlannedCommand> {
    let cli = Cli::try_parse_from(std::iter::once("gitea-cli").chain(args.iter().copied()))?;
    plan_command(&cli)
}

fn params(args: &[&str], tool: &str) -> Value {
    match plan(args).unwrap() {
        PlannedCommand::ToolCall {
            tool: actual,
            params,
            filter: None,
        } => {
            assert_eq!(actual, tool);
            params
        }
        other => panic!("unexpected: {other:?}"),
    }
}

fn project(subcommand: &str, args: &[&str]) -> Value {
    params(
        &[&["projects", subcommand, "--project-id", "3"], args].concat(),
        "project_write",
    )
}

#[test]
fn help_covers_new_commands_and_parameters() {
    Cli::command().debug_assert();
    for (group, subcommand, flags) in [
        ("projects", "columns-move", vec!["--column-id"]),
        ("projects", "column-set-default", vec!["--column-id"]),
        (
            "projects",
            "issue-move",
            vec!["--column-id", "--issue-id", "--sorting"],
        ),
        ("projects", "column-create", vec!["--color"]),
        ("projects", "column-update", vec!["--color", "--sorting"]),
        ("repos", "file", vec!["--sha", "--ref", "--path"]),
    ] {
        let err = Cli::try_parse_from(["gitea-cli", group, subcommand, "--help"]).unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::DisplayHelp);
        for flag in flags {
            assert!(err.to_string().contains(flag));
        }
    }
}

#[test]
fn file_defaults_are_left_to_server_and_sha_can_override_ref() {
    let base = ["repos", "file", "--owner", "team", "--repo", "app"];
    assert_eq!(
        params(&base, "get_file_contents"),
        json!({"owner":"team","repo":"app"})
    );
    assert_eq!(
        params(
            &[
                &base[..],
                &[
                    "--sha",
                    "abc123",
                    "--ref",
                    "release/v1",
                    "--path",
                    "docs/中文.md",
                    "--start-line",
                    "2",
                    "--end-line",
                    "4",
                    "--with-lines"
                ]
            ]
            .concat(),
            "get_file_contents"
        ),
        json!({"owner":"team","repo":"app","sha":"abc123","ref":"release/v1","path":"docs/中文.md","start_line":2,"end_line":4,"with_lines":true})
    );
    assert_eq!(
        params(
            &[&base[..], &["--sha", "abc123", "--path", "/"]].concat(),
            "get_file_contents"
        ),
        json!({"owner":"team","repo":"app","sha":"abc123","path":"/"})
    );
}

#[test]
fn columns_support_color_and_partial_updates_without_nulls() {
    assert_eq!(
        project("column-create", &["--title", "Todo", "--color", "#aAbBcC"]),
        json!({"method":"create_column","project_id":3,"title":"Todo","color":"#aAbBcC"})
    );
    for (args, patch) in [
        (vec!["--title", "Done"], json!({"title":"Done"})),
        (vec!["--color", "FF0000"], json!({"color":"FF0000"})),
        (vec!["--color", ""], json!({"color":""})),
        (vec!["--sorting", "-128"], json!({"sorting":-128})),
        (vec!["--sorting", "127"], json!({"sorting":127})),
        (
            vec!["--title", "Done", "--color", "#00ff00", "--sorting", "0"],
            json!({"title":"Done","color":"#00ff00","sorting":0}),
        ),
    ] {
        let mut expected = json!({"method":"update_column","project_id":3,"column_id":4});
        expected
            .as_object_mut()
            .unwrap()
            .extend(patch.as_object().unwrap().clone());
        assert_eq!(
            project(
                "column-update",
                &[&["--column-id", "4"], args.as_slice()].concat()
            ),
            expected
        );
    }
}

#[test]
fn columns_move_preserves_order_and_project_scopes() {
    for (scope, extra) in [
        (vec![], json!({})),
        (vec!["--org", "team"], json!({"org":"team"})),
        (
            vec!["--owner", "team", "--repo", "app"],
            json!({"owner":"team","repo":"app"}),
        ),
    ] {
        let mut expected = json!({"method":"move_columns","project_id":3,"column_ids":[8,2,5]});
        expected
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        assert_eq!(
            project(
                "columns-move",
                &[
                    scope.as_slice(),
                    &["--column-id", "8,2", "--column-id", "5"]
                ]
                .concat()
            ),
            expected
        );
    }
}

#[test]
fn default_column_and_issue_position_use_new_methods() {
    assert_eq!(
        project("column-set-default", &["--org", "team", "--column-id", "4"]),
        json!({"method":"set_default_column","project_id":3,"org":"team","column_id":4})
    );
    let base = [
        "--owner",
        "team",
        "--repo",
        "app",
        "--column-id",
        "4",
        "--issue-id",
        "987",
    ];
    let expected = json!({"method":"move_issue","project_id":3,"owner":"team","repo":"app","column_id":4,"issue_id":987});
    assert_eq!(project("issue-move", &base), expected);
    for sorting in [-1, 0, 128, 1000] {
        let mut with_position = expected.clone();
        with_position["sorting"] = json!(sorting);
        assert_eq!(
            project(
                "issue-move",
                &[&base[..], &["--sorting", &sorting.to_string()]].concat()
            ),
            with_position
        );
    }
}

#[test]
fn project_invalid_inputs_fail_before_any_call() {
    for args in [
        vec!["column-update", "--column-id", "4"],
        vec!["column-update", "--column-id", "4", "--sorting", "-129"],
        vec!["column-update", "--column-id", "4", "--sorting", "128"],
        vec!["column-create", "--title", "Todo", "--color", "red"],
        vec!["column-update", "--column-id", "4", "--color", "#fff"],
        vec!["columns-move"],
        vec!["columns-move", "--column-id", "2,2"],
        vec!["columns-move", "--column-id", "2", "--owner", "team"],
        vec!["column-set-default"],
        vec![
            "column-set-default",
            "--column-id",
            "4",
            "--org",
            "team",
            "--owner",
            "team",
            "--repo",
            "app",
        ],
        vec!["issue-move", "--issue-id", "7"],
        vec!["issue-move", "--column-id", "4"],
        vec![
            "issue-move",
            "--column-id",
            "4",
            "--issue-id",
            "7",
            "--sorting",
            "1.5",
        ],
    ] {
        assert!(
            plan(&[&["projects", args[0], "--project-id", "3"], &args[1..]].concat()).is_err(),
            "{args:?}"
        );
    }
}

#[test]
fn file_structured_content_and_directory_arrays_keep_existing_output_contract() {
    let file = json!({"path":"a.txt","content":"aGVsbG8=","encoding":"base64"});
    let raw = json!({"content":[{"type":"text","text":file.to_string()}],"structuredContent":file});
    let normalized = normalize_tool_result(raw.clone());
    assert_eq!(normalized["content"], raw["content"]);
    assert_eq!(normalized["structuredContent"], file);
    assert_eq!(normalized["parsed"], file);
    assert_eq!(
        select_fields(
            &json!({"result":normalized}),
            &[
                "result.parsed.content".to_string(),
                "result.structuredContent.encoding".to_string()
            ]
        )
        .unwrap(),
        json!({"result":{"parsed":{"content":"aGVsbG8="},"structuredContent":{"encoding":"base64"}}})
    );
    let directory = json!([{"name":"a.txt","type":"file"},{"name":"docs","type":"dir"}]);
    let normalized =
        normalize_tool_result(json!({"content":[{"type":"text","text":directory.to_string()}]}));
    assert_eq!(normalized["parsed"], directory);
    assert!(normalized.get("structuredContent").is_none());
    // 大文件可能只有文本内容，仍可读取 parsed。
    assert_eq!(
        normalize_tool_result(json!({"content":[{"type":"text","text":file.to_string()}]}))["parsed"],
        file
    );
}
