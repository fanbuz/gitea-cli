mod resources;
use resources::*;
use std::{fs, path::PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use clap::{Args, Parser, Subcommand};
use regex::Regex;
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct ResultFilter {
    pub comment_ids: Vec<u64>,
}

impl ResultFilter {
    pub fn comment_ids(comment_ids: Vec<u64>) -> Self {
        Self { comment_ids }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PlannedCommand {
    Doctor,
    ConfigPath,
    ConfigInit {
        host: String,
        force: bool,
    },
    ConfigShow,
    ConfigValidate,
    ToolsList,
    ToolCall {
        tool: String,
        params: Value,
        filter: Option<ResultFilter>,
    },
    Resolve {
        result: Value,
    },
}

impl PlannedCommand {
    pub fn tool_call(tool: impl Into<String>, params: Value) -> Self {
        Self::ToolCall {
            tool: tool.into(),
            params,
            filter: None,
        }
    }

    pub fn filtered_tool_call(
        tool: impl Into<String>,
        params: Value,
        filter: ResultFilter,
    ) -> Self {
        Self::ToolCall {
            tool: tool.into(),
            params,
            filter: Some(filter),
        }
    }

    pub fn resolve(result: Value) -> Self {
        Self::Resolve { result }
    }
}

#[derive(Debug, Clone, Parser)]
#[command(
    name = "gitea-cli",
    version,
    about = "CLI wrapper around a configured Gitea MCP server",
    after_help = concat!("当前版本: ", env!("CARGO_PKG_VERSION"))
)]
pub struct Cli {
    #[arg(
        long,
        global = true,
        value_name = "PATH",
        help = "指定 gitea-cli 配置文件路径"
    )]
    pub config: Option<PathBuf>,
    #[arg(long, global = true, help = "指定 gitea-cli 配置 profile")]
    pub profile: Option<String>,
    #[arg(long, global = true, help = "输出紧凑 JSON")]
    pub json: bool,
    #[arg(
        long,
        global = true,
        value_delimiter = ',',
        help = "仅在 JSON 输出中保留指定字段，支持逗号分隔和点号路径"
    )]
    pub fields: Vec<String>,
    #[command(subcommand)]
    pub command: Command,
}

impl Cli {
    pub fn try_parse_from<I, T>(itr: I) -> clap::error::Result<Self>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        <Self as Parser>::try_parse_from(itr)
    }
}

#[derive(Debug, Clone, Subcommand)]
pub enum Command {
    /// 检查 gitea-cli 与底层 Gitea MCP 配置是否可用
    Doctor,
    /// 管理 gitea-cli 配置文件
    Config(ConfigCommand),
    /// 查看 gitea-cli 封装后的 MCP 工具能力
    Tools(ToolsCommand),
    /// 读取当前认证用户信息
    Me,
    /// 查询当前用户可访问的组织
    Orgs(OrgsCommand),
    /// 查询仓库列表、分支和文件树
    Repos(ReposCommand),
    /// 管理项目、列及项目 issue（Gitea v28+）
    Projects(crate::projects::ProjectsCommand),
    /// 查询和管理仓库 release
    Releases(ReleasesCommand),
    /// 查询和管理仓库 tag
    Tags(TagsCommand),
    /// 查询提交历史和单个 commit 详情
    Commits(CommitsCommand),
    /// 管理 issue、评论、labels 与 time tracking
    Issues(IssuesCommand),
    /// 管理仓库与组织 labels
    Labels(LabelsCommand),
    /// 管理仓库 milestones
    Milestones(MilestonesCommand),
    /// 查询 pull request 列表、详情和 diff
    Pulls(PullsCommand),
    /// 查询与控制 Actions workflow、run、job 和日志预览
    Actions(ActionsCommand),
    /// 从 Gitea URL 解析 owner、repo、issue 或 pull 坐标
    Resolve(ResolveCommand),
    /// 直接调用底层 MCP 工具，作为原始逃生口
    Mcp(McpCommand),
}

#[derive(Debug, Clone, Args)]
pub struct ConfigCommand {
    #[command(subcommand)]
    pub command: ConfigSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum ConfigSubcommand {
    /// 输出当前将要使用的配置文件路径
    Path,
    /// 生成最小可编辑配置文件
    Init(ConfigInitArgs),
    /// 展示脱敏后的配置
    Show,
    /// 校验配置结构、命令和认证来源
    Validate,
}

#[derive(Debug, Clone, Args)]
pub struct ConfigInitArgs {
    /// Gitea 服务地址
    #[arg(long)]
    pub host: String,
    /// 覆盖已存在的配置文件
    #[arg(long)]
    pub force: bool,
}

#[derive(Debug, Clone, Args)]
pub struct ToolsCommand {
    #[command(subcommand)]
    pub command: ToolsSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum ToolsSubcommand {
    /// 列出 gitea-cli 已封装的工具能力
    List,
}

#[derive(Debug, Clone, Args)]
pub struct OrgsCommand {
    #[command(subcommand)]
    pub command: OrgsSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum OrgsSubcommand {
    /// 列出当前用户可访问的组织
    List(PageArgs),
    /// 创建组织
    Create(OrgCreateArgs),
}

#[derive(Debug, Clone, Args)]
pub struct OrgCreateArgs {
    #[arg(long)]
    pub username: String,
    #[arg(long)]
    pub full_name: Option<String>,
    #[arg(long)]
    pub description: Option<String>,
    #[arg(long)]
    pub website: Option<String>,
    #[arg(long, value_parser = ["public", "limited", "private"])]
    pub visibility: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct ReposCommand {
    #[command(subcommand)]
    pub command: ReposSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum ReposSubcommand {
    /// 查看仓库详情
    Get(RepoTargetArgs),
    /// 更新仓库设置或替换主题
    Update(RepoUpdateArgs),
    /// 查看指定分支
    BranchGet(BranchGetArgs),
    /// 列出分支保护规则
    BranchProtections(RepoTargetArgs),
    /// 查看分支保护规则
    BranchProtectionGet(RuleArgs),
    /// 创建分支保护规则
    BranchProtectionCreate(RuleCreateArgs),
    /// 修改分支保护规则
    BranchProtectionUpdate(RuleUpdateArgs),
    /// 删除分支保护规则
    BranchProtectionDelete(Confirm<RuleArgs>),
    /// 列出当前用户仓库，或按组织列出仓库
    List(RepoListArgs),
    /// 列出指定仓库的分支
    Branches(RepoTargetWithPageArgs),
    /// 创建仓库分支
    BranchCreate(RepoBranchCreateArgs),
    /// 重命名仓库分支
    BranchRename(RepoBranchRenameArgs),
    /// 删除仓库分支
    BranchDelete(RepoBranchDeleteArgs),
    /// 读取指定仓库在某个 ref 下的文件树
    Tree(RepoTreeArgs),
    /// 读取指定目录内容
    Dir(RepoDirArgs),
    /// 读取文件内容或列出目录；默认读取仓库根目录
    File(RepoFileArgs),
    /// 创建仓库文件
    FileCreate(RepoFileWriteArgs),
    /// 更新仓库文件
    FileUpdate(RepoFileUpdateArgs),
    /// 在单次提交中创建、编辑、重命名或删除多个文件
    FilesWrite(crate::file_write::FilesWriteArgs),
    /// 删除仓库文件
    FileDelete(RepoFileDeleteArgs),
}

#[derive(Debug, Clone, Args)]
pub struct ReleasesCommand {
    #[command(subcommand)]
    pub command: ReleasesSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum ReleasesSubcommand {
    /// 按标签读取 release
    GetByTag(TagTargetArgs),
    /// 更新 release，空字符串保持原值
    Update(ReleaseUpdateArgs),
    /// 管理发布附件
    #[command(subcommand)]
    Assets(Assets),
    /// 列出指定仓库的 release 列表
    List(RepoTargetWithPageArgs),
    /// 读取指定仓库的最新 release
    Latest(RepoTargetArgs),
    /// 按 ID 读取单个 release 详情
    Get(ReleaseTargetArgs),
    /// 创建 release
    Create(ReleaseCreateArgs),
    /// 删除 release
    Delete(ReleaseDeleteArgs),
}

#[derive(Debug, Clone, Args)]
pub struct TagsCommand {
    #[command(subcommand)]
    pub command: TagsSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum TagsSubcommand {
    /// 列出指定仓库的 tag 列表
    List(RepoTargetWithPageArgs),
    /// 按名称读取单个 tag 详情
    Get(TagTargetArgs),
    /// 创建 tag
    Create(TagCreateArgs),
    /// 删除 tag
    Delete(TagDeleteArgs),
}

#[derive(Debug, Clone, Args)]
pub struct CommitsCommand {
    #[command(subcommand)]
    pub command: CommitsSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum CommitsSubcommand {
    /// 列出指定仓库的提交历史
    List(CommitsListArgs),
    /// 按 SHA 读取单个 commit 详情
    Get(CommitTargetArgs),
    /// 比较两个分支、tag 或提交之间的 commits 和文件变更
    Compare(CommitCompareArgs),
    /// 读取提交、分支或 tag 的汇总状态及各检查结果
    Status(CommitStatusArgs),
    /// 为提交创建 CI 或审查状态
    StatusCreate(CommitStatusCreateArgs),
}

#[derive(Debug, Clone, Args)]
pub struct IssuesCommand {
    #[command(subcommand)]
    pub command: IssuesSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum IssuesSubcommand {
    /// 列出仓库 issue 列表
    List(IssuesListArgs),
    /// 读取单个 issue 详情
    Get(IssueTargetArgs),
    /// 列出仓库可指派的用户
    AssigneeCandidates(RepoTargetArgs),
    /// 读取单个 issue 的评论列表
    Comments(IssueCommentsArgs),
    /// 根据评论 ID 读取单条评论
    CommentGet(IssueCommentGetArgs),
    /// 列出当前 issue 的阻塞项
    BlockedBy(IssueDependencyListArgs),
    /// 列出被当前 issue 阻塞的项
    Blocking(IssueDependencyListArgs),
    /// 添加 issue 依赖
    DependencyAdd(IssueDependencyArgs),
    /// 删除 issue 依赖
    DependencyRemove(IssueDependencyArgs),
    /// 按关键词跨仓库搜索 issue 或 pull request
    Search(IssueSearchArgs),
    /// 创建 issue
    Create(IssueCreateArgs),
    /// 更新 issue
    Update(IssueUpdateArgs),
    /// 为 issue 添加评论
    CommentAdd(IssueCommentAddArgs),
    /// 编辑 issue 评论
    CommentEdit(IssueCommentEditArgs),
    /// 删除 issue 评论
    CommentDelete(Confirm<IssueCommentGetArgs>),
    /// 读取 issue 当前 labels
    Labels(IssueTargetArgs),
    /// 为 issue 添加 labels
    LabelsAdd(IssueLabelsArgs),
    /// 从 issue 删除一个 label
    LabelRemove(IssueLabelRemoveArgs),
    /// 用一组 labels 替换 issue 当前 labels
    LabelsReplace(IssueLabelsArgs),
    /// 清空 issue 当前 labels
    LabelsClear(IssueDangerousTargetArgs),
    /// 读取、下载、上传或删除 issue 与评论附件
    Attachments(IssueAttachmentsCommand),
    /// 读取或写入 issue time tracking
    Time(IssueTimeCommand),
}

#[derive(Debug, Clone, Args)]
pub struct IssueAttachmentsCommand {
    #[command(subcommand)]
    pub command: IssueAttachmentsSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum IssueAttachmentsSubcommand {
    /// 上传 issue 或评论附件
    Upload(UploadArgs<IssueAttachmentScopeArgs>),
    /// 删除 issue 或评论附件
    Delete(Confirm<IssueAttachmentGetArgs>),
    /// 列出 issue 或评论附件
    List(IssueAttachmentScopeArgs),
    /// 读取单个 issue 或评论附件的元数据
    Get(IssueAttachmentGetArgs),
    /// 下载 issue 或评论附件
    Download(IssueAttachmentDownloadArgs),
}

#[derive(Debug, Clone, Args)]
pub struct IssueTimeCommand {
    #[command(subcommand)]
    pub command: IssueTimeSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum IssueTimeSubcommand {
    /// 读取 issue time tracking 记录
    List(IssueTimeListArgs),
    /// 启动 issue stopwatch
    Start(IssueTargetArgs),
    /// 停止 issue stopwatch
    Stop(IssueTargetArgs),
    /// 清空 issue stopwatch
    ResetStopwatch(IssueDangerousTargetArgs),
    /// 为 issue 增加 tracked time
    Add(IssueTimeAddArgs),
    /// 删除一条 issue time 记录
    Delete(IssueTimeDeleteArgs),
}

#[derive(Debug, Clone, Args)]
pub struct PullsCommand {
    #[command(subcommand)]
    pub command: PullsSubcommand,
}

#[derive(Debug, Clone, Args)]
pub struct LabelsCommand {
    #[command(subcommand)]
    pub command: LabelsSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum LabelsSubcommand {
    /// 列出仓库 labels
    RepoList(RepoTargetWithPageArgs),
    /// 读取单个仓库 label
    RepoGet(RepoLabelTargetArgs),
    /// 创建仓库 label
    RepoCreate(RepoLabelCreateArgs),
    /// 编辑仓库 label
    RepoEdit(RepoLabelEditArgs),
    /// 删除仓库 label
    RepoDelete(RepoLabelDeleteArgs),
    /// 列出组织 labels
    OrgList(OrgLabelsListArgs),
    /// 创建组织 label
    OrgCreate(OrgLabelCreateArgs),
    /// 编辑组织 label
    OrgEdit(OrgLabelEditArgs),
    /// 删除组织 label
    OrgDelete(OrgLabelDeleteArgs),
}

#[derive(Debug, Clone, Args)]
pub struct MilestonesCommand {
    #[command(subcommand)]
    pub command: MilestonesSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum MilestonesSubcommand {
    /// 列出仓库 milestones
    List(MilestoneListArgs),
    /// 读取单个 milestone
    Get(MilestoneTargetArgs),
    /// 创建 milestone
    Create(MilestoneCreateArgs),
    /// 编辑 milestone
    Edit(MilestoneEditArgs),
    /// 删除 milestone
    Delete(MilestoneDeleteArgs),
}

#[derive(Debug, Clone, Subcommand)]
pub enum PullsSubcommand {
    /// 列出仓库 pull request 列表
    List(PullsListArgs),
    /// 创建 pull request
    Create(PullCreateArgs),
    /// 更新 pull request
    Update(PullUpdateArgs),
    /// 合并 pull request
    Merge(PullMergeArgs),
    /// 读取单个 pull request 详情
    Get(PullTargetArgs),
    /// 列出 PR 的 commits
    Commits(PullReadArgs),
    /// 按源分支和目标分支查找 PR
    ByBranches(PullByBranchesArgs),
    /// 按 commit SHA 查找关联 PR
    ByCommit(PullByCommitArgs),
    /// 列出仓库可请求审查的用户
    ReviewerCandidates(RepoTargetArgs),
    /// 读取 PR 普通讨论评论
    Comments(PullReadArgs),
    /// 读取 CI 状态，可等待 pending 状态结束
    Status(PullStatusArgs),
    /// 读取 pull request review 列表
    Reviews(PullTargetArgs),
    /// 读取单个 pull request review
    ReviewGet(PullReviewTargetArgs),
    /// 为 pull request 添加 reviewer
    ReviewersAdd(PullReviewersArgs),
    /// 为 pull request 移除 reviewer
    ReviewersRemove(PullReviewersArgs),
    /// 创建 pull request review
    ReviewCreate(PullReviewCreateArgs),
    /// 提交 pull request review
    ReviewSubmit(PullReviewSubmitArgs),
    /// 删除 pull request review
    ReviewDelete(PullReviewDeleteArgs),
    /// 撤销 pull request review
    ReviewDismiss(PullReviewDismissArgs),
    /// 回复 pull request review 评论
    ReviewCommentReply(PullReviewCommentReplyArgs),
    /// 将 pull request review 评论线程标记为 resolved
    ReviewThreadResolve(PullReviewThreadArgs),
    /// 将 pull request review 评论线程恢复为 unresolved
    ReviewThreadUnresolve(PullReviewThreadArgs),
    /// 读取单个 pull request 的 diff
    Diff(PullDiffArgs),
    /// 读取 pull request review 评论列表
    ReviewComments(PullReviewCommentsArgs),
}

#[derive(Debug, Clone, Args)]
pub struct ActionsCommand {
    #[command(subcommand)]
    pub command: ActionsSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum ActionsSubcommand {
    /// 删除工作流运行记录
    RunDelete(Confirm<ActionsRunTargetArgs>),
    /// 列出指定仓库的 workflow
    Workflows(RepoTargetArgs),
    /// 列出指定仓库的 workflow runs
    Runs(ActionsRunsArgs),
    /// 列出仓库 jobs，或按 run 读取 jobs
    Jobs(ActionsJobsArgs),
    /// 读取单个 Actions job 的完整详情
    Job(ActionsJobTargetArgs),
    /// 预览某个 job 的日志尾部
    LogPreview(ActionsLogPreviewArgs),
    /// 触发 workflow 运行
    Dispatch(ActionsDispatchArgs),
    /// 取消指定 run
    Cancel(ActionsRunTargetArgs),
    /// 重跑指定 run
    Rerun(ActionsRunTargetArgs),
    /// 重跑指定 run 中的一个 job
    RerunJob(ActionsRerunJobArgs),
    /// 仅重跑指定 run 中失败的 jobs
    RerunFailedJobs(ActionsRunTargetArgs),
    /// 批准等待审批的 run（Gitea 1.28+）
    Approve(ActionsRunTargetArgs),
    /// 启用 workflow
    WorkflowEnable(ActionsWorkflowTargetArgs),
    /// 禁用 workflow
    WorkflowDisable(ActionsWorkflowTargetArgs),
}

#[derive(Debug, Clone, Args)]
pub struct ResolveCommand {
    #[command(subcommand)]
    pub command: ResolveSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum ResolveSubcommand {
    /// 解析仓库 URL
    Repo(ResolveUrlArgs),
    /// 解析 issue URL
    Issue(ResolveUrlArgs),
    /// 解析 pull request URL
    Pull(ResolveUrlArgs),
}

#[derive(Debug, Clone, Args)]
pub struct ResolveUrlArgs {
    /// 要解析的 Gitea 页面 URL
    pub url: String,
}

#[derive(Debug, Clone, Args)]
pub struct McpCommand {
    #[command(subcommand)]
    pub command: McpSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum McpSubcommand {
    /// 直接调用底层 MCP 工具
    Call(McpCallArgs),
}

#[derive(Debug, Clone, Args)]
pub struct McpCallArgs {
    /// 底层 MCP 工具名
    pub tool_name: String,
    /// 传给底层 MCP 工具的 JSON 参数
    #[arg(long, default_value = "{}")]
    pub params: String,
}

#[derive(Debug, Clone, Args)]
pub struct PageArgs {
    /// 页码，从 1 开始
    #[arg(long, default_value_t = 1)]
    pub page: u32,
    /// 每页返回条数
    #[arg(long = "page-size", default_value_t = 30)]
    pub page_size: u32,
}

#[derive(Debug, Clone, Args)]
pub struct RepoTargetArgs {
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
}

#[derive(Debug, Clone, Args)]
pub struct RepoTargetWithPageArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct RepoListArgs {
    /// 组织名；不传时列出当前用户自己的仓库
    #[arg(long)]
    pub owner: Option<String>,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct RepoTreeArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 要读取的分支、tag 或 commit，默认 main
    #[arg(long = "ref", default_value = "main")]
    pub git_ref: String,
    /// 是否递归展开整个文件树
    #[arg(long)]
    pub recursive: bool,
    /// 页码，从 1 开始
    #[arg(long, default_value_t = 1)]
    pub page: u32,
    /// 每页返回条数
    #[arg(long = "page-size", default_value_t = 100)]
    pub page_size: u32,
}

#[derive(Debug, Clone, Args)]
pub struct RepoDirArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 要读取的分支、tag 或 commit，默认 main
    #[arg(long = "ref", default_value = "main")]
    pub git_ref: String,
    /// 目录路径；不传时读取仓库根目录
    #[arg(long, default_value = "/")]
    pub path: String,
}

#[derive(Debug, Clone, Args)]
pub struct RepoFileArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 要读取的分支、tag 或 commit；不传时使用仓库默认分支
    #[arg(long = "ref")]
    pub git_ref: Option<String>,
    /// commit SHA；同时指定 --ref 时优先使用 SHA
    #[arg(long)]
    pub sha: Option<String>,
    /// 文件或目录路径；不传时读取仓库根目录 /
    #[arg(long)]
    pub path: Option<String>,
    /// 是否在结果中附带逐行内容
    #[arg(long = "with-lines")]
    pub with_lines: bool,
    /// 起始行（从 1 开始）
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    pub start_line: Option<u32>,
    /// 结束行（包含）
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    pub end_line: Option<u32>,
}

#[derive(Debug, Clone, Args)]
pub struct RepoFileContentArgs {
    /// 文件内容
    #[arg(long, conflicts_with = "content_file")]
    pub content: Option<String>,
    /// 从本地文件读取内容
    #[arg(long = "content-file", conflicts_with = "content")]
    pub content_file: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct RepoFileWriteArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 仓库内文件路径
    #[arg(long)]
    pub path: String,
    /// 目标分支名
    #[arg(long = "branch")]
    pub branch_name: String,
    /// 提交消息
    #[arg(long)]
    pub message: String,
    /// 在新分支上创建文件
    #[arg(long = "new-branch")]
    pub new_branch_name: Option<String>,
    #[command(flatten)]
    pub content: RepoFileContentArgs,
}

#[derive(Debug, Clone, Args)]
pub struct RepoFileUpdateArgs {
    /// 精确替换数组，JSON 或 @文件；与完整内容互斥
    #[arg(long, conflicts_with_all = ["content", "content_file"])]
    pub edits: Option<String>,
    #[command(flatten)]
    pub write: RepoFileWriteArgs,
    /// 当前文件 SHA，用于并发保护
    #[arg(long)]
    pub sha: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct RepoFileDeleteArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 仓库内文件路径
    #[arg(long)]
    pub path: String,
    /// 目标分支名
    #[arg(long = "branch")]
    pub branch_name: String,
    /// 当前文件 SHA
    #[arg(long)]
    pub sha: Option<String>,
    /// 提交消息
    #[arg(long)]
    pub message: String,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct RepoBranchCreateArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 新分支名
    #[arg(long)]
    pub branch: String,
    /// 作为起点的已有分支名
    #[arg(long = "from")]
    pub old_branch: String,
}

#[derive(Debug, Clone, Args)]
pub struct RepoBranchRenameArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 当前分支名
    #[arg(long)]
    pub branch: String,
    /// 重命名后的分支名
    #[arg(long = "new-name")]
    pub new_name: String,
}

#[derive(Debug, Clone, Args)]
pub struct RepoBranchDeleteArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 要删除的分支名
    #[arg(long)]
    pub branch: String,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct RepoLabelTargetArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Label ID
    #[arg(long)]
    pub id: u64,
}

#[derive(Debug, Clone, Args)]
pub struct RepoLabelCreateArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Label 名称
    #[arg(long)]
    pub name: String,
    /// Label 颜色，格式为 #RRGGBB
    #[arg(long)]
    pub color: String,
    /// Label 描述
    #[arg(long)]
    pub description: Option<String>,
    /// 创建归档 label
    #[arg(long)]
    pub archived: bool,
    /// 与同一 scope 的其他标签互斥
    #[arg(long)]
    pub exclusive: bool,
}

#[derive(Debug, Clone, Args)]
pub struct RepoLabelEditArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Label ID
    #[arg(long)]
    pub id: u64,
    /// Label 名称
    #[arg(long)]
    pub name: Option<String>,
    /// Label 颜色，格式为 #RRGGBB
    #[arg(long)]
    pub color: Option<String>,
    /// Label 描述
    #[arg(long)]
    pub description: Option<String>,
    /// 是否归档，显式传 true 或 false
    #[arg(long)]
    pub archived: Option<bool>,
    /// 是否互斥，显式传 true 或 false
    #[arg(long)]
    pub exclusive: Option<bool>,
}

#[derive(Debug, Clone, Args)]
pub struct RepoLabelDeleteArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Label ID
    #[arg(long)]
    pub id: u64,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct OrgLabelsListArgs {
    /// 组织名
    #[arg(long)]
    pub org: String,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct OrgLabelCreateArgs {
    /// 组织名
    #[arg(long)]
    pub org: String,
    /// Label 名称
    #[arg(long)]
    pub name: String,
    /// Label 颜色，格式为 #RRGGBB
    #[arg(long)]
    pub color: String,
    /// Label 描述
    #[arg(long)]
    pub description: Option<String>,
    /// 是否为 exclusive label
    #[arg(long)]
    pub exclusive: bool,
}

#[derive(Debug, Clone, Args)]
pub struct OrgLabelEditArgs {
    /// 组织名
    #[arg(long)]
    pub org: String,
    /// Label ID
    #[arg(long)]
    pub id: u64,
    /// Label 名称
    #[arg(long)]
    pub name: Option<String>,
    /// Label 颜色，格式为 #RRGGBB
    #[arg(long)]
    pub color: Option<String>,
    /// Label 描述
    #[arg(long)]
    pub description: Option<String>,
    /// 是否为 exclusive label，显式传 true 或 false
    #[arg(long)]
    pub exclusive: Option<bool>,
}

#[derive(Debug, Clone, Args)]
pub struct OrgLabelDeleteArgs {
    /// 组织名
    #[arg(long)]
    pub org: String,
    /// Label ID
    #[arg(long)]
    pub id: u64,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct ReleaseTargetArgs {
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
    /// Release ID
    #[arg(long)]
    pub id: u64,
}

#[derive(Debug, Clone, Args)]
pub struct ReleaseCreateArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Release 对应的 tag 名称
    #[arg(long = "tag")]
    pub tag_name: String,
    /// Release 标题
    #[arg(long)]
    pub title: String,
    /// Release 指向的分支、tag 或 commit
    #[arg(long = "target")]
    pub target_ref: String,
    /// Release 正文
    #[arg(long)]
    pub body: Option<String>,
    /// 创建 draft release
    #[arg(long)]
    pub draft: bool,
    /// 创建 pre-release
    #[arg(long = "pre-release")]
    pub pre_release: bool,
}

#[derive(Debug, Clone, Args)]
pub struct ReleaseDeleteArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Release ID
    #[arg(long)]
    pub id: u64,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct MilestoneTargetArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Milestone ID
    #[arg(long)]
    pub id: u64,
}

#[derive(Debug, Clone, Args)]
pub struct MilestoneListArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Milestone 状态
    #[arg(long)]
    pub state: Option<String>,
    /// Milestone 名称关键字
    #[arg(long)]
    pub name: Option<String>,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct MilestoneCreateArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Milestone 标题
    #[arg(long)]
    pub title: String,
    /// Milestone 描述
    #[arg(long)]
    pub description: Option<String>,
    /// 截止时间，使用 ISO 8601
    #[arg(long = "due-on")]
    pub due_on: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct MilestoneEditArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Milestone ID
    #[arg(long)]
    pub id: u64,
    /// Milestone 标题
    #[arg(long)]
    pub title: Option<String>,
    /// Milestone 描述
    #[arg(long)]
    pub description: Option<String>,
    /// 截止时间，使用 ISO 8601
    #[arg(long = "due-on")]
    pub due_on: Option<String>,
    /// Milestone 状态
    #[arg(long)]
    pub state: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct MilestoneDeleteArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Milestone ID
    #[arg(long)]
    pub id: u64,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct TagTargetArgs {
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
    /// Tag 名称
    #[arg(long = "tag")]
    pub tag_name: String,
}

#[derive(Debug, Clone, Args)]
pub struct TagCreateArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Tag 名称
    #[arg(long = "tag")]
    pub tag_name: String,
    /// Tag 指向的分支、tag 或 commit
    #[arg(long = "target")]
    pub target_ref: Option<String>,
    /// Annotated tag 消息
    #[arg(long)]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct TagDeleteArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Tag 名称
    #[arg(long = "tag")]
    pub tag_name: String,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct CommitTargetArgs {
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
    /// Commit SHA
    #[arg(long)]
    pub sha: String,
    /// 同时返回 unified diff
    #[arg(long)]
    pub include_diff: bool,
}

#[derive(Debug, Clone, Args)]
pub struct CommitCompareArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 基准分支、tag 或 SHA
    #[arg(long)]
    pub base: String,
    /// 目标分支、tag 或 SHA
    #[arg(long)]
    pub head: String,
}

#[derive(Debug, Clone, Args)]
pub struct CommitStatusArgs {
    /// 等待状态完成的秒数（0 到 45）
    #[arg(long, value_parser = clap::value_parser!(u32).range(0..=45))]
    pub wait_seconds: Option<u32>,
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Commit SHA、分支或 tag
    #[arg(long = "ref")]
    pub git_ref: String,
}

#[derive(Debug, Clone, Args)]
pub struct CommitStatusCreateArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Commit SHA
    #[arg(long)]
    pub sha: String,
    #[arg(long, value_parser = ["pending", "success", "error", "failure", "warning"])]
    pub state: String,
    /// 检查名称，例如 ci/build
    #[arg(long)]
    pub context: Option<String>,
    #[arg(long)]
    pub description: Option<String>,
    /// 检查详情链接
    #[arg(long)]
    pub target_url: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct CommitsListArgs {
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
    /// 起始分支、tag 或 commit SHA
    #[arg(long)]
    pub sha: Option<String>,
    /// 只返回包含指定文件或目录路径的提交
    #[arg(long)]
    pub path: Option<String>,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct IssueTargetArgs {
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
    /// Issue 编号
    #[arg(long)]
    pub index: u64,
}

#[derive(Debug, Clone, Args)]
pub struct IssueCreateArgs {
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
    /// Issue 标题
    #[arg(long)]
    pub title: String,
    /// Issue 正文
    #[arg(long)]
    pub body: Option<String>,
    /// 指派用户，可重复传入
    #[arg(long = "assignee")]
    pub assignees: Vec<String>,
    /// Label ID，可重复传入
    #[arg(long = "label-id")]
    pub label_ids: Vec<u64>,
    /// 标签名称，可重复传入，也可与 --label-id 混用
    #[arg(long = "label")]
    pub label_names: Vec<String>,
    /// Milestone 编号
    #[arg(long)]
    pub milestone: Option<u64>,
    /// 关联分支名
    #[arg(long = "ref")]
    pub git_ref: Option<String>,
    /// 截止时间，使用 ISO 8601
    #[arg(long)]
    pub deadline: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct IssueUpdateArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    /// Issue 标题
    #[arg(long)]
    pub title: Option<String>,
    /// Issue 正文
    #[arg(long)]
    pub body: Option<String>,
    /// Issue 状态
    #[arg(long)]
    pub state: Option<String>,
    /// 指派用户，可重复传入
    #[arg(long = "assignee")]
    pub assignees: Vec<String>,
    /// Label ID，可重复传入
    #[arg(long = "label-id")]
    pub label_ids: Vec<u64>,
    /// 标签名称，可重复传入，也可与 --label-id 混用
    #[arg(long = "label")]
    pub label_names: Vec<String>,
    /// Milestone 编号
    #[arg(long)]
    pub milestone: Option<u64>,
    /// 关联分支名
    #[arg(long = "ref")]
    pub git_ref: Option<String>,
    /// 截止时间，使用 ISO 8601
    #[arg(long)]
    pub deadline: Option<String>,
    /// 清空截止时间
    #[arg(long)]
    pub remove_deadline: bool,
}

#[derive(Debug, Clone, Args)]
pub struct IssueCommentAddArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    /// 评论正文
    #[arg(long)]
    pub body: String,
}

#[derive(Debug, Clone, Args)]
pub struct IssueCommentEditArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    /// 评论 ID
    #[arg(long = "comment-id")]
    pub comment_id: u64,
    /// 评论正文
    #[arg(long)]
    pub body: String,
}

#[derive(Debug, Clone, Args)]
pub struct IssueAttachmentScopeArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Issue 编号；与 --comment-id 二选一
    #[arg(long, conflicts_with = "comment_id")]
    pub index: Option<u64>,
    /// 评论 ID；与 --index 二选一
    #[arg(long = "comment-id", conflicts_with = "index")]
    pub comment_id: Option<u64>,
}

#[derive(Debug, Clone, Args)]
pub struct IssueAttachmentGetArgs {
    #[command(flatten)]
    pub scope: IssueAttachmentScopeArgs,
    /// 附件 ID
    #[arg(long = "attachment-id")]
    pub attachment_id: u64,
}

#[derive(Debug, Clone, Args)]
pub struct IssueAttachmentDownloadArgs {
    #[command(flatten)]
    pub scope: IssueAttachmentScopeArgs,
    /// 附件 ID；使用时还需通过 --index 或 --comment-id 指定所属对象
    #[arg(long = "attachment-id", conflicts_with = "attachment_uuid")]
    pub attachment_id: Option<u64>,
    /// 附件 UUID；可直接下载，无需指定所属 issue 或评论
    #[arg(long = "attachment-uuid", conflicts_with = "attachment_id")]
    pub attachment_uuid: Option<String>,
    /// 将附件写入这个精确路径；不传时由 MCP 返回内联结果
    #[arg(long = "output-path")]
    pub output_path: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct CommentFilterArgs {
    /// 评论 ID，可重复传入
    #[arg(long = "comment-id")]
    pub comment_ids: Vec<u64>,
}

#[derive(Debug, Clone, Args)]
pub struct IssueCommentGetArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    #[arg(long)]
    pub comment_id: u64,
}

#[derive(Debug, Clone, Args)]
pub struct IssueDependencyListArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct IssueDependencyArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    #[arg(long, value_parser = ["blocked_by", "blocking"])]
    pub dependency_type: String,
    #[arg(long)]
    pub related_issue_number: u64,
    #[arg(long)]
    pub related_owner: Option<String>,
    #[arg(long)]
    pub related_repo: Option<String>,
    /// 删除依赖时必须确认
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct IssueCommentsArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    #[command(flatten)]
    pub filter: CommentFilterArgs,
}

#[derive(Debug, Clone, Args)]
pub struct IssueLabelsArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    /// Label ID，可重复传入
    #[arg(long = "label-id", required_unless_present = "label_names")]
    pub label_ids: Vec<u64>,
    /// 标签名称，可重复传入，也可与 --label-id 混用
    #[arg(long = "label")]
    pub label_names: Vec<String>,
}

#[derive(Debug, Clone, Args)]
pub struct IssueLabelRemoveArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    /// Label ID
    #[arg(
        long = "label-id",
        required_unless_present = "label",
        conflicts_with = "label"
    )]
    pub label_id: Option<u64>,
    /// 标签名称，与 --label-id 二选一
    #[arg(long)]
    pub label: Option<String>,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct IssueDangerousTargetArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct IssueTimeListArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct IssueTimeAddArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    /// 要增加的秒数
    #[arg(long = "seconds")]
    pub seconds: u64,
}

#[derive(Debug, Clone, Args)]
pub struct IssueTimeDeleteArgs {
    #[command(flatten)]
    pub target: IssueTargetArgs,
    /// Time entry ID
    #[arg(long)]
    pub id: u64,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct IssuesListArgs {
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
    /// Issue 状态过滤，默认 open
    #[arg(long, default_value = "open")]
    pub state: String,
    /// 按标签过滤，可重复传入
    #[arg(long)]
    pub labels: Vec<String>,
    /// 仅返回此时间之后更新的 issue
    #[arg(long)]
    pub since: Option<String>,
    /// 仅返回此时间之前更新的 issue
    #[arg(long)]
    pub before: Option<String>,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct IssueSearchArgs {
    /// 搜索关键词
    #[arg(long)]
    pub query: String,
    /// 限定 owner 或组织
    #[arg(long)]
    pub owner: Option<String>,
    /// 按状态过滤
    #[arg(long)]
    pub state: Option<String>,
    /// 按标签过滤，可重复传入
    #[arg(long)]
    pub labels: Vec<String>,
    /// 页码，从 1 开始
    #[arg(long, default_value_t = 1)]
    pub page: u32,
    /// 每页返回条数
    #[arg(long = "page-size", default_value_t = 30)]
    pub page_size: u32,
}

#[derive(Debug, Clone, Args)]
pub struct PullTargetArgs {
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
    /// Pull request 编号
    #[arg(long)]
    pub index: u64,
}

#[derive(Debug, Clone, Args)]
pub struct PullDiffArgs {
    /// 只显示指定文件的差异
    #[arg(long)]
    pub path: Option<String>,
    #[command(flatten)]
    pub target: PullTargetArgs,
    /// 是否包含二进制文件变更
    #[arg(long)]
    pub binary: bool,
}

#[derive(Debug, Clone, Args)]
pub struct PullReviewTargetArgs {
    #[command(flatten)]
    pub target: PullTargetArgs,
    /// Review ID
    #[arg(long = "review-id")]
    pub review_id: u64,
}

#[derive(Debug, Clone, Args)]
pub struct PullReviewersArgs {
    #[command(flatten)]
    pub target: PullTargetArgs,
    /// Reviewer 用户名，可重复传入
    #[arg(long = "reviewer", required = true)]
    pub reviewers: Vec<String>,
}

#[derive(Debug, Clone, Args)]
pub struct PullReviewCreateArgs {
    #[command(flatten)]
    pub target: PullTargetArgs,
    /// Review 对应的 commit SHA
    #[arg(long = "commit-id")]
    pub commit_id: Option<String>,
    /// Review 正文
    #[arg(long)]
    pub body: String,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum PullReviewSubmitState {
    Approved,
    RequestChanges,
    Comment,
}

impl PullReviewSubmitState {
    fn as_api_value(&self) -> &'static str {
        match self {
            Self::Approved => "APPROVED",
            Self::RequestChanges => "REQUEST_CHANGES",
            Self::Comment => "COMMENT",
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct PullReviewSubmitArgs {
    #[command(flatten)]
    pub target: PullReviewTargetArgs,
    /// Review 结果
    #[arg(long)]
    pub state: PullReviewSubmitState,
    /// Review 正文
    #[arg(long)]
    pub body: String,
}

#[derive(Debug, Clone, Args)]
pub struct PullReviewDeleteArgs {
    #[command(flatten)]
    pub target: PullReviewTargetArgs,
    /// 确认执行危险操作
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Clone, Args)]
pub struct PullReviewDismissArgs {
    #[command(flatten)]
    pub target: PullReviewTargetArgs,
    /// Dismiss 原因
    #[arg(long)]
    pub message: String,
}

#[derive(Debug, Clone, Args)]
pub struct PullReviewCommentReplyArgs {
    #[command(flatten)]
    pub target: PullTargetArgs,
    /// 要回复的 review comment ID
    #[arg(long = "comment-id")]
    pub comment_id: u64,
    /// 回复正文
    #[arg(long)]
    pub body: String,
}

#[derive(Debug, Clone, Args)]
pub struct PullReviewThreadArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Review thread 第一条评论的 ID
    #[arg(long = "comment-id")]
    pub comment_id: u64,
}

#[derive(Debug, Clone, Args)]
pub struct PullReviewCommentsArgs {
    #[command(flatten)]
    pub target: PullTargetArgs,
    /// Review ID；不传时读取整个 pull request 的 review comments
    #[arg(long = "review-id")]
    pub review_id: Option<u64>,
    #[command(flatten)]
    pub filter: CommentFilterArgs,
}

#[derive(Debug, Clone, Args)]
pub struct PullCreateArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 源分支名
    #[arg(long)]
    pub head: String,
    /// 目标分支名
    #[arg(long)]
    pub base: String,
    /// Pull request 标题
    #[arg(long)]
    pub title: String,
    /// Pull request 正文
    #[arg(long)]
    pub body: Option<String>,
    /// Label ID，可重复传入
    #[arg(long = "label-id")]
    pub label_ids: Vec<u64>,
    /// 标签名称，可重复传入，也可与 --label-id 混用
    #[arg(long = "label")]
    pub label_names: Vec<String>,
    /// 指派用户，可重复传入
    #[arg(long = "assignee")]
    pub assignees: Vec<String>,
    /// Milestone 编号
    #[arg(long)]
    pub milestone: Option<u64>,
    /// Reviewer 用户名，可重复传入
    #[arg(long = "reviewer")]
    pub reviewers: Vec<String>,
    /// Reviewer 团队，可重复传入
    #[arg(long = "team-reviewer")]
    pub team_reviewers: Vec<String>,
    /// 是否创建为 draft
    #[arg(long)]
    pub draft: bool,
    /// 截止时间，使用 ISO 8601
    #[arg(long)]
    pub deadline: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct PullUpdateArgs {
    #[command(flatten)]
    pub target: PullTargetArgs,
    /// Pull request 标题
    #[arg(long)]
    pub title: Option<String>,
    /// Pull request 正文
    #[arg(long)]
    pub body: Option<String>,
    /// Pull request 状态
    #[arg(long)]
    pub state: Option<String>,
    /// 目标分支名
    #[arg(long)]
    pub base: Option<String>,
    /// 指派用户，可重复传入
    #[arg(long = "assignee")]
    pub assignees: Vec<String>,
    /// Label ID，可重复传入
    #[arg(long = "label-id")]
    pub label_ids: Vec<u64>,
    /// 标签名称，可重复传入，也可与 --label-id 混用
    #[arg(long = "label")]
    pub label_names: Vec<String>,
    /// Milestone 编号
    #[arg(long)]
    pub milestone: Option<u64>,
    /// 截止时间，使用 ISO 8601
    #[arg(long)]
    pub deadline: Option<String>,
    /// 清空截止时间
    #[arg(long)]
    pub remove_deadline: bool,
    /// 是否允许 maintainer 修改
    #[arg(long = "allow-maintainer-edit")]
    pub allow_maintainer_edit: Option<bool>,
    /// 是否设置为 draft
    #[arg(long)]
    pub draft: Option<bool>,
}

#[derive(Debug, Clone, Args)]
pub struct PullMergeArgs {
    #[command(flatten)]
    pub target: PullTargetArgs,
    /// 合并策略
    #[arg(long = "merge-style")]
    pub merge_style: Option<PullMergeStyle>,
    /// 合并标题
    #[arg(long)]
    pub title: Option<String>,
    /// 合并消息
    #[arg(long)]
    pub message: Option<String>,
    /// 合并后删除分支
    #[arg(long)]
    pub delete_branch: bool,
    /// 强制合并
    #[arg(long)]
    pub force_merge: bool,
    /// 当检查通过后自动合并
    #[arg(long = "merge-when-checks-succeed")]
    pub merge_when_checks_succeed: bool,
    /// 期望的 head commit SHA
    #[arg(long = "head-commit-id")]
    pub head_commit_id: Option<String>,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum PullMergeStyle {
    Merge,
    Rebase,
    RebaseMerge,
    Squash,
    FastForwardOnly,
}

impl PullMergeStyle {
    fn as_api_value(&self) -> &'static str {
        match self {
            Self::Merge => "merge",
            Self::Rebase => "rebase",
            Self::RebaseMerge => "rebase-merge",
            Self::Squash => "squash",
            Self::FastForwardOnly => "fast-forward-only",
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct PullsListArgs {
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
    /// Pull request 状态过滤，默认 open
    #[arg(long, default_value = "open")]
    pub state: String,
    /// 排序方式
    #[arg(long)]
    pub sort: Option<String>,
    /// 里程碑编号过滤
    #[arg(long)]
    pub milestone: Option<u64>,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct PullReadArgs {
    #[command(flatten)]
    pub target: PullTargetArgs,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct PullByBranchesArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    #[arg(long)]
    pub base: String,
    #[arg(long)]
    pub head: String,
}

#[derive(Debug, Clone, Args)]
pub struct PullByCommitArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    #[arg(long)]
    pub sha: String,
}

#[derive(Debug, Clone, Args)]
pub struct PullStatusArgs {
    #[command(flatten)]
    pub target: PullTargetArgs,
    #[arg(long, value_parser = clap::value_parser!(u32).range(0..=45))]
    pub wait_seconds: Option<u32>,
}

#[derive(Debug, Clone, Args)]
pub struct ActionsRunsArgs {
    #[arg(long)]
    pub branch: Option<String>,
    #[arg(long)]
    pub head_sha: Option<String>,
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 按运行状态过滤
    #[arg(long)]
    pub status: Option<String>,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct ActionsJobsArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 指定 workflow run ID；不传则列出仓库 jobs
    #[arg(long = "run-id")]
    pub run_id: Option<u64>,
    /// 按 job 状态过滤
    #[arg(long)]
    pub status: Option<String>,
    #[command(flatten)]
    pub page: PageArgs,
}

#[derive(Debug, Clone, Args)]
pub struct ActionsJobTargetArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Job ID
    #[arg(long = "job-id")]
    pub job_id: u64,
}

#[derive(Debug, Clone, Args)]
pub struct ActionsLogPreviewArgs {
    /// 按正则表达式匹配日志
    #[arg(long)]
    pub pattern: Option<String>,
    /// 每处匹配前后保留的行数，默认 2
    #[arg(long, requires = "pattern")]
    pub context_lines: Option<u64>,
    /// 从字节偏移所在行开始，可传上次结果的 bytes
    #[arg(long)]
    pub offset: Option<u64>,
    /// Gitea 仓库所属 owner 或组织
    #[arg(long)]
    pub owner: String,
    /// Gitea 仓库名
    #[arg(long)]
    pub repo: String,
    /// Job ID
    #[arg(long = "job-id")]
    pub job_id: u64,
    /// 保留筛选结果末尾的行数，默认 200
    #[arg(long = "tail-lines")]
    pub tail_lines: Option<u64>,
    /// 返回日志的最大字节数，默认 65536
    #[arg(long = "max-bytes")]
    pub max_bytes: Option<u64>,
}

#[derive(Debug, Clone, Args)]
pub struct ActionsDispatchArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Workflow ID 或文件名
    #[arg(long = "workflow-id")]
    pub workflow_id: String,
    /// 触发 workflow 的分支或 tag
    #[arg(long = "ref")]
    pub git_ref: String,
    /// Workflow inputs，支持内联 JSON 或 @file
    #[arg(long)]
    pub inputs: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct ActionsRunTargetArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Workflow run ID
    #[arg(long = "run-id")]
    pub run_id: u64,
}

#[derive(Debug, Clone, Args)]
pub struct ActionsRerunJobArgs {
    #[command(flatten)]
    pub target: ActionsRunTargetArgs,
    #[arg(long)]
    pub job_id: u64,
}

#[derive(Debug, Clone, Args)]
pub struct ActionsWorkflowTargetArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// Workflow ID 或文件名
    #[arg(long)]
    pub workflow_id: String,
}

pub fn plan_command(cli: &Cli) -> Result<PlannedCommand> {
    match &cli.command {
        Command::Doctor => Ok(PlannedCommand::Doctor),
        Command::Config(command) => match &command.command {
            ConfigSubcommand::Path => Ok(PlannedCommand::ConfigPath),
            ConfigSubcommand::Init(args) => Ok(PlannedCommand::ConfigInit {
                host: args.host.clone(),
                force: args.force,
            }),
            ConfigSubcommand::Show => Ok(PlannedCommand::ConfigShow),
            ConfigSubcommand::Validate => Ok(PlannedCommand::ConfigValidate),
        },
        Command::Tools(command) => match &command.command {
            ToolsSubcommand::List => Ok(PlannedCommand::ToolsList),
        },
        Command::Me => Ok(PlannedCommand::tool_call("get_me", json!({}))),
        Command::Orgs(command) => match &command.command {
            OrgsSubcommand::Create(args) => {
                let mut params = Map::new();
                params.insert("username".into(), json!(args.username));
                insert_optional_string(&mut params, "full_name", args.full_name.as_deref());
                insert_optional_string(&mut params, "description", args.description.as_deref());
                insert_optional_string(&mut params, "website", args.website.as_deref());
                insert_optional_string(&mut params, "visibility", args.visibility.as_deref());
                Ok(PlannedCommand::tool_call(
                    "create_organization",
                    Value::Object(params),
                ))
            }
            OrgsSubcommand::List(args) => Ok(PlannedCommand::tool_call(
                "get_user_orgs",
                json!({
                    "page": args.page,
                    "per_page": args.page_size
                }),
            )),
        },
        Command::Projects(command) => crate::projects::plan(command),
        Command::Repos(command) => plan_repos(command),
        Command::Releases(command) => plan_releases(command),
        Command::Tags(command) => plan_tags(command),
        Command::Commits(command) => plan_commits(command),
        Command::Issues(command) => plan_issues(command),
        Command::Labels(command) => plan_labels(command),
        Command::Milestones(command) => plan_milestones(command),
        Command::Pulls(command) => plan_pulls(command),
        Command::Actions(command) => plan_actions(command),
        Command::Resolve(command) => plan_resolve(command),
        Command::Mcp(command) => plan_mcp(command),
    }
}

fn plan_repos(command: &ReposCommand) -> Result<PlannedCommand> {
    match &command.command {
        ReposSubcommand::Get(a) => Ok(PlannedCommand::tool_call(
            "repo_read",
            repo_params("get", a).into(),
        )),
        ReposSubcommand::Update(a) => a.plan(),
        ReposSubcommand::BranchGet(a) => Ok(PlannedCommand::tool_call(
            "branch_read",
            json!({"method":"get","owner":a.target.owner,"repo":a.target.repo,"branch":a.branch}),
        )),
        ReposSubcommand::BranchProtections(a) => Ok(PlannedCommand::tool_call(
            "repo_read",
            repo_params("list_branch_protections", a).into(),
        )),
        ReposSubcommand::BranchProtectionGet(a) => {
            a.plan("repo_read", "get_branch_protection", None)
        }
        ReposSubcommand::BranchProtectionCreate(a) => a.rule.plan(
            "repo_write",
            "create_branch_protection",
            a.options.as_deref(),
        ),
        ReposSubcommand::BranchProtectionUpdate(a) => {
            a.rule
                .plan("repo_write", "update_branch_protection", Some(&a.options))
        }
        ReposSubcommand::BranchProtectionDelete(a) => {
            require_yes(a.yes, "删除分支保护规则")?;
            a.args.plan("repo_write", "delete_branch_protection", None)
        }
        ReposSubcommand::List(args) => {
            if let Some(owner) = &args.owner {
                Ok(PlannedCommand::tool_call(
                    "repo_read",
                    json!({
                        "method": "list_org_repos",
                        "org": owner,
                        "page": args.page.page,
                        "per_page": args.page.page_size
                    }),
                ))
            } else {
                Ok(PlannedCommand::tool_call(
                    "repo_read",
                    json!({
                        "method": "list_my_repos",
                        "page": args.page.page,
                        "per_page": args.page.page_size
                    }),
                ))
            }
        }
        ReposSubcommand::Branches(args) => Ok(PlannedCommand::tool_call(
            "branch_read",
            json!({
                "method": "list",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "page": args.page.page,
                "per_page": args.page.page_size
            }),
        )),
        ReposSubcommand::BranchCreate(args) => Ok(PlannedCommand::tool_call(
            "branch_write",
            json!({
                "method": "create",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "branch": args.branch,
                "old_branch": args.old_branch
            }),
        )),
        ReposSubcommand::BranchRename(args) => Ok(PlannedCommand::tool_call(
            "branch_write",
            json!({
                "method": "rename",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "branch": args.branch,
                "new_name": args.new_name
            }),
        )),
        ReposSubcommand::BranchDelete(args) => {
            require_yes(args.yes, "删除仓库分支")?;
            Ok(PlannedCommand::tool_call(
                "branch_write",
                json!({
                    "method": "delete",
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "branch": args.branch
                }),
            ))
        }
        ReposSubcommand::Tree(args) => Ok(PlannedCommand::tool_call(
            "get_repository_tree",
            json!({
                "owner": args.target.owner,
                "repo": args.target.repo,
                "tree_sha": args.git_ref,
                "recursive": args.recursive,
                "page": args.page,
                "per_page": args.page_size
            }),
        )),
        ReposSubcommand::Dir(args) => Ok(PlannedCommand::tool_call(
            "get_dir_contents",
            json!({
                "owner": args.target.owner,
                "repo": args.target.repo,
                "ref": args.git_ref,
                "path": args.path
            }),
        )),
        ReposSubcommand::File(args) => {
            if matches!((args.start_line, args.end_line), (Some(start), Some(end)) if start > end) {
                bail!("--start-line 不能大于 --end-line");
            }
            let mut params = json!({"owner": args.target.owner, "repo": args.target.repo});
            if args.with_lines {
                params["with_lines"] = json!(true);
            }
            for (key, value) in [
                ("ref", &args.git_ref),
                ("sha", &args.sha),
                ("path", &args.path),
            ] {
                if let Some(value) = value {
                    params[key] = json!(value);
                }
            }
            if let Some(v) = args.start_line {
                params["start_line"] = json!(v);
            }
            if let Some(v) = args.end_line {
                params["end_line"] = json!(v);
            }
            Ok(PlannedCommand::tool_call("get_file_contents", params))
        }
        ReposSubcommand::FilesWrite(args) => crate::file_write::plan(args),
        ReposSubcommand::FileCreate(args) => {
            let content = resolve_repo_file_content(&args.content)?;
            let mut params = Map::new();
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("branch_name".to_string(), json!(args.branch_name));
            params.insert("path".to_string(), json!(args.path));
            params.insert("content".to_string(), json!(content));
            params.insert("message".to_string(), json!(args.message));
            insert_optional_string(
                &mut params,
                "new_branch_name",
                args.new_branch_name.as_deref(),
            );
            Ok(PlannedCommand::tool_call(
                "create_or_update_file",
                Value::Object(params),
            ))
        }
        ReposSubcommand::FileUpdate(args) => {
            let payload = if let Some(raw) = &args.edits {
                ("edits", crate::file_write::parse_edits(raw)?)
            } else {
                (
                    "content",
                    json!(resolve_repo_file_content(&args.write.content)?),
                )
            };
            let sha = args
                .sha
                .as_deref()
                .ok_or_else(|| anyhow!("更新仓库文件需要显式传入 --sha"))?;
            let mut params = Map::new();
            params.insert("owner".to_string(), json!(args.write.target.owner));
            params.insert("repo".to_string(), json!(args.write.target.repo));
            params.insert("branch_name".to_string(), json!(args.write.branch_name));
            params.insert("path".to_string(), json!(args.write.path));
            params.insert(payload.0.to_string(), payload.1);
            params.insert("message".to_string(), json!(args.write.message));
            params.insert("sha".to_string(), json!(sha));
            insert_optional_string(
                &mut params,
                "new_branch_name",
                args.write.new_branch_name.as_deref(),
            );
            Ok(PlannedCommand::tool_call(
                "create_or_update_file",
                Value::Object(params),
            ))
        }
        ReposSubcommand::FileDelete(args) => {
            require_yes(args.yes, "删除仓库文件")?;
            let sha = args
                .sha
                .as_deref()
                .ok_or_else(|| anyhow!("删除仓库文件需要显式传入 --sha"))?;
            Ok(PlannedCommand::tool_call(
                "delete_file",
                json!({
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "branch_name": args.branch_name,
                    "path": args.path,
                    "message": args.message,
                    "sha": sha
                }),
            ))
        }
    }
}

fn plan_issues(command: &IssuesCommand) -> Result<PlannedCommand> {
    match &command.command {
        IssuesSubcommand::CommentDelete(a) => {
            require_yes(a.yes, "删除 issue 评论")?;
            let mut p = repo_params("delete_comment", &a.args.target);
            p.insert("comment_id".into(), json!(a.args.comment_id));
            Ok(PlannedCommand::tool_call("issue_write", p.into()))
        }
        IssuesSubcommand::AssigneeCandidates(args) => Ok(PlannedCommand::tool_call(
            "issue_read",
            json!({"method": "get_assignee_candidates", "owner": args.owner, "repo": args.repo}),
        )),
        IssuesSubcommand::CommentGet(args) => Ok(PlannedCommand::tool_call(
            "issue_read",
            json!({"method":"get_comment", "owner":args.target.owner, "repo":args.target.repo, "comment_id":args.comment_id}),
        )),
        IssuesSubcommand::BlockedBy(args) | IssuesSubcommand::Blocking(args) => {
            let method = if matches!(command.command, IssuesSubcommand::BlockedBy(_)) {
                "get_blocked_by"
            } else {
                "get_blocking"
            };
            Ok(PlannedCommand::tool_call(
                "issue_read",
                json!({"method":method,
                "owner":args.target.owner,"repo":args.target.repo,"issue_number":args.target.index,
                "page":args.page.page,"per_page":args.page.page_size}),
            ))
        }
        IssuesSubcommand::DependencyAdd(args) | IssuesSubcommand::DependencyRemove(args) => {
            let remove = matches!(command.command, IssuesSubcommand::DependencyRemove(_));
            if remove {
                require_yes(args.yes, "删除 issue 依赖")?;
            }
            let mut params = json!({"method":if remove {"remove_dependency"} else {"add_dependency"},
                "owner":args.target.owner,"repo":args.target.repo,"issue_number":args.target.index,
                "dependency_type":args.dependency_type,"related_issue_number":args.related_issue_number});
            if let Some(v) = &args.related_owner {
                params["related_owner"] = json!(v);
            }
            if let Some(v) = &args.related_repo {
                params["related_repo"] = json!(v);
            }
            Ok(PlannedCommand::tool_call("issue_write", params))
        }
        IssuesSubcommand::List(args) => {
            let mut params = Map::new();
            params.insert("owner".to_string(), json!(args.owner));
            params.insert("repo".to_string(), json!(args.repo));
            params.insert("state".to_string(), json!(args.state));
            params.insert("page".to_string(), json!(args.page.page));
            params.insert("per_page".to_string(), json!(args.page.page_size));
            if !args.labels.is_empty() {
                params.insert("labels".to_string(), json!(args.labels));
            }
            insert_optional_string(&mut params, "since", args.since.as_deref());
            insert_optional_string(&mut params, "before", args.before.as_deref());
            Ok(PlannedCommand::tool_call(
                "list_issues",
                Value::Object(params),
            ))
        }
        IssuesSubcommand::Get(args) => Ok(PlannedCommand::tool_call(
            "issue_read",
            json!({
                "owner": args.owner,
                "repo": args.repo,
                "issue_number": args.index,
                "method": "get"
            }),
        )),
        IssuesSubcommand::Comments(args) => Ok(with_optional_comment_filter(
            PlannedCommand::tool_call(
                "issue_read",
                json!({
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "issue_number": args.target.index,
                    "method": "get_comments"
                }),
            ),
            &args.filter.comment_ids,
        )),
        IssuesSubcommand::Search(args) => {
            let mut params = Map::new();
            params.insert("query".to_string(), json!(args.query));
            params.insert("type".to_string(), json!("issues"));
            params.insert("page".to_string(), json!(args.page));
            params.insert("per_page".to_string(), json!(args.page_size));
            insert_optional_string(&mut params, "owner", args.owner.as_deref());
            insert_optional_string(&mut params, "state", args.state.as_deref());
            if !args.labels.is_empty() {
                params.insert("labels".to_string(), json!(args.labels.join(",")));
            }
            Ok(PlannedCommand::tool_call(
                "search_issues",
                Value::Object(params),
            ))
        }
        IssuesSubcommand::Create(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("create"));
            params.insert("owner".to_string(), json!(args.owner));
            params.insert("repo".to_string(), json!(args.repo));
            params.insert("title".to_string(), json!(args.title));
            insert_optional_string(&mut params, "body", args.body.as_deref());
            insert_optional_string(&mut params, "ref", args.git_ref.as_deref());
            insert_optional_string(&mut params, "deadline", args.deadline.as_deref());
            insert_optional_u64(&mut params, "milestone", args.milestone);
            insert_optional_string_list(&mut params, "assignees", &args.assignees);
            insert_labels(&mut params, &args.label_ids, &args.label_names);
            Ok(PlannedCommand::tool_call(
                "issue_write",
                Value::Object(params),
            ))
        }
        IssuesSubcommand::Update(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("update"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("issue_number".to_string(), json!(args.target.index));
            insert_optional_string(&mut params, "title", args.title.as_deref());
            insert_optional_string(&mut params, "body", args.body.as_deref());
            insert_optional_string(&mut params, "state", args.state.as_deref());
            insert_optional_string(&mut params, "ref", args.git_ref.as_deref());
            insert_optional_string(&mut params, "deadline", args.deadline.as_deref());
            insert_optional_u64(&mut params, "milestone", args.milestone);
            insert_optional_string_list(&mut params, "assignees", &args.assignees);
            insert_labels(&mut params, &args.label_ids, &args.label_names);
            if args.remove_deadline {
                params.insert("remove_deadline".to_string(), json!(true));
            }
            Ok(PlannedCommand::tool_call(
                "issue_write",
                Value::Object(params),
            ))
        }
        IssuesSubcommand::CommentAdd(args) => Ok(PlannedCommand::tool_call(
            "issue_write",
            json!({
                "method": "add_comment",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "issue_number": args.target.index,
                "body": args.body
            }),
        )),
        IssuesSubcommand::CommentEdit(args) => Ok(PlannedCommand::tool_call(
            "issue_write",
            json!({
                "method": "update_comment",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "issue_number": args.target.index,
                "comment_id": args.comment_id,
                "body": args.body
            }),
        )),
        IssuesSubcommand::Labels(args) => Ok(PlannedCommand::tool_call(
            "issue_read",
            json!({
                "owner": args.owner,
                "repo": args.repo,
                "issue_number": args.index,
                "method": "get_labels"
            }),
        )),
        IssuesSubcommand::LabelsAdd(args) => Ok(PlannedCommand::tool_call(
            "issue_write",
            json!({
                "method": "add_labels",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "issue_number": args.target.index,
                "labels": labels(&args.label_ids, &args.label_names)
            }),
        )),
        IssuesSubcommand::LabelRemove(args) => {
            require_yes(args.yes, "删除 issue label")?;
            Ok(PlannedCommand::tool_call(
                "issue_write",
                json!({
                    "method": "remove_label",
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "issue_number": args.target.index,
                    "label_id": args.label_id.map(Value::from).unwrap_or_else(|| json!(args.label))
                }),
            ))
        }
        IssuesSubcommand::LabelsReplace(args) => Ok(PlannedCommand::tool_call(
            "issue_write",
            json!({
                "method": "replace_labels",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "issue_number": args.target.index,
                "labels": labels(&args.label_ids, &args.label_names)
            }),
        )),
        IssuesSubcommand::LabelsClear(args) => {
            require_yes(args.yes, "清空 issue labels")?;
            Ok(PlannedCommand::tool_call(
                "issue_write",
                json!({
                    "method": "clear_labels",
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "issue_number": args.target.index
                }),
            ))
        }
        IssuesSubcommand::Attachments(command) => plan_issue_attachments(command),
        IssuesSubcommand::Time(command) => plan_issue_time(command),
    }
}

fn plan_issue_attachments(command: &IssueAttachmentsCommand) -> Result<PlannedCommand> {
    match &command.command {
        IssueAttachmentsSubcommand::Upload(a) => {
            let mut p = repo_params("add_attachment", &a.target.target);
            insert_attachment_scope(&mut p, &a.target)?;
            a.insert_file(&mut p)?;
            Ok(PlannedCommand::tool_call("issue_write", p.into()))
        }
        IssueAttachmentsSubcommand::Delete(a) => {
            require_yes(a.yes, "删除附件")?;
            let mut p = repo_params("delete_attachment", &a.args.scope.target);
            insert_attachment_scope(&mut p, &a.args.scope)?;
            p.insert("attachment_id".into(), json!(a.args.attachment_id));
            Ok(PlannedCommand::tool_call("issue_write", p.into()))
        }
        IssueAttachmentsSubcommand::List(args) => {
            let mut params = repo_params("get_attachments", &args.target);
            insert_attachment_scope(&mut params, args)?;
            Ok(PlannedCommand::tool_call(
                "issue_read",
                Value::Object(params),
            ))
        }
        IssueAttachmentsSubcommand::Get(args) => {
            let mut params = repo_params("get_attachment", &args.scope.target);
            insert_attachment_scope(&mut params, &args.scope)?;
            params.insert("attachment_id".to_string(), json!(args.attachment_id));
            Ok(PlannedCommand::tool_call(
                "issue_read",
                Value::Object(params),
            ))
        }
        IssueAttachmentsSubcommand::Download(args) => {
            let mut params = repo_params("download_attachment", &args.scope.target);

            match (&args.attachment_uuid, args.attachment_id) {
                (Some(uuid), None) => {
                    params.insert("attachment_uuid".to_string(), json!(uuid));
                    insert_optional_attachment_scope(&mut params, &args.scope)?;
                }
                (None, Some(attachment_id)) => {
                    insert_attachment_scope(&mut params, &args.scope)?;
                    params.insert("attachment_id".to_string(), json!(attachment_id));
                }
                (None, None) => {
                    return Err(anyhow!("下载附件需要 --attachment-id 或 --attachment-uuid"));
                }
                (Some(_), Some(_)) => unreachable!("clap rejects conflicting attachment keys"),
            }

            insert_optional_string(&mut params, "output_path", args.output_path.as_deref());
            Ok(PlannedCommand::tool_call(
                "issue_read",
                Value::Object(params),
            ))
        }
    }
}

fn repo_params(method: &str, target: &RepoTargetArgs) -> Map<String, Value> {
    let mut params = Map::new();
    params.insert("method".to_string(), json!(method));
    params.insert("owner".to_string(), json!(target.owner));
    params.insert("repo".to_string(), json!(target.repo));
    params
}

fn insert_attachment_scope(
    params: &mut Map<String, Value>,
    scope: &IssueAttachmentScopeArgs,
) -> Result<()> {
    match (scope.index, scope.comment_id) {
        (Some(issue_number), None) => {
            params.insert("issue_number".to_string(), json!(issue_number));
            Ok(())
        }
        (None, Some(comment_id)) => {
            params.insert("comment_id".to_string(), json!(comment_id));
            Ok(())
        }
        (None, None) => Err(anyhow!("附件元数据操作需要 --index 或 --comment-id")),
        (Some(_), Some(_)) => unreachable!("clap rejects conflicting attachment scopes"),
    }
}

fn insert_optional_attachment_scope(
    params: &mut Map<String, Value>,
    scope: &IssueAttachmentScopeArgs,
) -> Result<()> {
    match (scope.index, scope.comment_id) {
        (Some(issue_number), None) => {
            params.insert("issue_number".to_string(), json!(issue_number));
            Ok(())
        }
        (None, Some(comment_id)) => {
            params.insert("comment_id".to_string(), json!(comment_id));
            Ok(())
        }
        (None, None) => Ok(()),
        (Some(_), Some(_)) => unreachable!("clap rejects conflicting attachment scopes"),
    }
}

fn plan_issue_time(command: &IssueTimeCommand) -> Result<PlannedCommand> {
    match &command.command {
        IssueTimeSubcommand::List(args) => Ok(PlannedCommand::tool_call(
            "timetracking_read",
            json!({
                "method": "list_issue_times",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "issue_number": args.target.index,
                "page": args.page.page,
                "per_page": args.page.page_size
            }),
        )),
        IssueTimeSubcommand::Start(args) => Ok(PlannedCommand::tool_call(
            "timetracking_write",
            json!({
                "method": "start_stopwatch",
                "owner": args.owner,
                "repo": args.repo,
                "issue_number": args.index
            }),
        )),
        IssueTimeSubcommand::Stop(args) => Ok(PlannedCommand::tool_call(
            "timetracking_write",
            json!({
                "method": "stop_stopwatch",
                "owner": args.owner,
                "repo": args.repo,
                "issue_number": args.index
            }),
        )),
        IssueTimeSubcommand::ResetStopwatch(args) => {
            require_yes(args.yes, "清空 issue stopwatch")?;
            Ok(PlannedCommand::tool_call(
                "timetracking_write",
                json!({
                    "method": "delete_stopwatch",
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "issue_number": args.target.index
                }),
            ))
        }
        IssueTimeSubcommand::Add(args) => Ok(PlannedCommand::tool_call(
            "timetracking_write",
            json!({
                "method": "add_time",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "issue_number": args.target.index,
                "time": args.seconds
            }),
        )),
        IssueTimeSubcommand::Delete(args) => {
            require_yes(args.yes, "删除 issue time 记录")?;
            Ok(PlannedCommand::tool_call(
                "timetracking_write",
                json!({
                    "method": "delete_time",
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "issue_number": args.target.index,
                    "id": args.id
                }),
            ))
        }
    }
}

fn plan_labels(command: &LabelsCommand) -> Result<PlannedCommand> {
    match &command.command {
        LabelsSubcommand::RepoList(args) => Ok(PlannedCommand::tool_call(
            "label_read",
            json!({
                "method": "list_repo_labels",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "page": args.page.page,
                "per_page": args.page.page_size
            }),
        )),
        LabelsSubcommand::RepoGet(args) => Ok(PlannedCommand::tool_call(
            "label_read",
            json!({
                "method": "get_repo_label",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "id": args.id
            }),
        )),
        LabelsSubcommand::RepoCreate(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("create_repo_label"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("name".to_string(), json!(args.name));
            params.insert("color".to_string(), json!(args.color));
            insert_optional_string(&mut params, "description", args.description.as_deref());
            if args.archived {
                params.insert("is_archived".to_string(), json!(true));
            }
            if args.exclusive {
                params.insert("exclusive".to_string(), json!(true));
            }
            Ok(PlannedCommand::tool_call(
                "label_write",
                Value::Object(params),
            ))
        }
        LabelsSubcommand::RepoEdit(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("update_repo_label"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("id".to_string(), json!(args.id));
            insert_optional_string(&mut params, "name", args.name.as_deref());
            insert_optional_string(&mut params, "color", args.color.as_deref());
            insert_optional_string(&mut params, "description", args.description.as_deref());
            insert_optional_bool(&mut params, "is_archived", args.archived);
            insert_optional_bool(&mut params, "exclusive", args.exclusive);
            Ok(PlannedCommand::tool_call(
                "label_write",
                Value::Object(params),
            ))
        }
        LabelsSubcommand::RepoDelete(args) => {
            require_yes(args.yes, "删除 repo label")?;
            Ok(PlannedCommand::tool_call(
                "label_write",
                json!({
                    "method": "delete_repo_label",
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "id": args.id
                }),
            ))
        }
        LabelsSubcommand::OrgList(args) => Ok(PlannedCommand::tool_call(
            "label_read",
            json!({
                "method": "list_org_labels",
                "org": args.org,
                "page": args.page.page,
                "per_page": args.page.page_size
            }),
        )),
        LabelsSubcommand::OrgCreate(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("create_org_label"));
            params.insert("org".to_string(), json!(args.org));
            params.insert("name".to_string(), json!(args.name));
            params.insert("color".to_string(), json!(args.color));
            insert_optional_string(&mut params, "description", args.description.as_deref());
            if args.exclusive {
                params.insert("exclusive".to_string(), json!(true));
            }
            Ok(PlannedCommand::tool_call(
                "label_write",
                Value::Object(params),
            ))
        }
        LabelsSubcommand::OrgEdit(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("update_org_label"));
            params.insert("org".to_string(), json!(args.org));
            params.insert("id".to_string(), json!(args.id));
            insert_optional_string(&mut params, "name", args.name.as_deref());
            insert_optional_string(&mut params, "color", args.color.as_deref());
            insert_optional_string(&mut params, "description", args.description.as_deref());
            insert_optional_bool(&mut params, "exclusive", args.exclusive);
            Ok(PlannedCommand::tool_call(
                "label_write",
                Value::Object(params),
            ))
        }
        LabelsSubcommand::OrgDelete(args) => {
            require_yes(args.yes, "删除 org label")?;
            Ok(PlannedCommand::tool_call(
                "label_write",
                json!({
                    "method": "delete_org_label",
                    "org": args.org,
                    "id": args.id
                }),
            ))
        }
    }
}

fn plan_milestones(command: &MilestonesCommand) -> Result<PlannedCommand> {
    match &command.command {
        MilestonesSubcommand::List(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("list"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("page".to_string(), json!(args.page.page));
            params.insert("per_page".to_string(), json!(args.page.page_size));
            insert_optional_string(&mut params, "state", args.state.as_deref());
            insert_optional_string(&mut params, "name", args.name.as_deref());
            Ok(PlannedCommand::tool_call(
                "milestone_read",
                Value::Object(params),
            ))
        }
        MilestonesSubcommand::Get(args) => Ok(PlannedCommand::tool_call(
            "milestone_read",
            json!({
                "method": "get",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "id": args.id
            }),
        )),
        MilestonesSubcommand::Create(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("create"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("title".to_string(), json!(args.title));
            insert_optional_string(&mut params, "description", args.description.as_deref());
            insert_optional_string(&mut params, "due_on", args.due_on.as_deref());
            Ok(PlannedCommand::tool_call(
                "milestone_write",
                Value::Object(params),
            ))
        }
        MilestonesSubcommand::Edit(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("update"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("id".to_string(), json!(args.id));
            insert_optional_string(&mut params, "title", args.title.as_deref());
            insert_optional_string(&mut params, "description", args.description.as_deref());
            insert_optional_string(&mut params, "due_on", args.due_on.as_deref());
            insert_optional_string(&mut params, "state", args.state.as_deref());
            Ok(PlannedCommand::tool_call(
                "milestone_write",
                Value::Object(params),
            ))
        }
        MilestonesSubcommand::Delete(args) => {
            require_yes(args.yes, "删除 milestone")?;
            Ok(PlannedCommand::tool_call(
                "milestone_write",
                json!({
                    "method": "delete",
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "id": args.id
                }),
            ))
        }
    }
}

fn plan_releases(command: &ReleasesCommand) -> Result<PlannedCommand> {
    match &command.command {
        ReleasesSubcommand::GetByTag(a) => Ok(PlannedCommand::tool_call(
            "release_read",
            json!({"method":"get_by_tag","owner":a.owner,"repo":a.repo,"tag":a.tag_name}),
        )),
        ReleasesSubcommand::Update(a) => a.plan(),
        ReleasesSubcommand::Assets(a) => a.plan(),
        ReleasesSubcommand::List(args) => Ok(PlannedCommand::tool_call(
            "release_read",
            json!({
                "method": "list",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "page": args.page.page,
                "per_page": args.page.page_size
            }),
        )),
        ReleasesSubcommand::Latest(args) => Ok(PlannedCommand::tool_call(
            "release_read",
            json!({
                "method": "get_latest",
                "owner": args.owner,
                "repo": args.repo
            }),
        )),
        ReleasesSubcommand::Get(args) => Ok(PlannedCommand::tool_call(
            "release_read",
            json!({
                "method": "get",
                "owner": args.owner,
                "repo": args.repo,
                "id": args.id
            }),
        )),
        ReleasesSubcommand::Create(args) => {
            let mut params = Map::new();
            params.insert("method".into(), json!("create"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("tag_name".to_string(), json!(args.tag_name));
            params.insert("title".to_string(), json!(args.title));
            params.insert("target".to_string(), json!(args.target_ref));
            insert_optional_string(&mut params, "body", args.body.as_deref());
            if args.draft {
                params.insert("is_draft".to_string(), json!(true));
            }
            if args.pre_release {
                params.insert("is_pre_release".to_string(), json!(true));
            }
            Ok(PlannedCommand::tool_call(
                "release_write",
                Value::Object(params),
            ))
        }
        ReleasesSubcommand::Delete(args) => {
            require_yes(args.yes, "删除 release")?;
            Ok(PlannedCommand::tool_call(
                "release_write",
                json!({
                    "method": "delete",
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "id": args.id
                }),
            ))
        }
    }
}

fn plan_tags(command: &TagsCommand) -> Result<PlannedCommand> {
    match &command.command {
        TagsSubcommand::List(args) => Ok(PlannedCommand::tool_call(
            "tag_read",
            json!({
                "method": "list",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "page": args.page.page,
                "per_page": args.page.page_size
            }),
        )),
        TagsSubcommand::Get(args) => Ok(PlannedCommand::tool_call(
            "tag_read",
            json!({
                "method": "get",
                "owner": args.owner,
                "repo": args.repo,
                "tag_name": args.tag_name
            }),
        )),
        TagsSubcommand::Create(args) => {
            let mut params = Map::new();
            params.insert("method".into(), json!("create"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("tag_name".to_string(), json!(args.tag_name));
            insert_optional_string(&mut params, "target", args.target_ref.as_deref());
            insert_optional_string(&mut params, "message", args.message.as_deref());
            Ok(PlannedCommand::tool_call(
                "tag_write",
                Value::Object(params),
            ))
        }
        TagsSubcommand::Delete(args) => {
            require_yes(args.yes, "删除 tag")?;
            Ok(PlannedCommand::tool_call(
                "tag_write",
                json!({
                    "method": "delete",
                    "owner": args.target.owner,
                    "repo": args.target.repo,
                    "tag_name": args.tag_name
                }),
            ))
        }
    }
}

fn plan_commits(command: &CommitsCommand) -> Result<PlannedCommand> {
    match &command.command {
        CommitsSubcommand::List(args) => {
            let mut params = Map::new();
            params.insert("method".into(), json!("list"));
            params.insert("owner".to_string(), json!(args.owner));
            params.insert("repo".to_string(), json!(args.repo));
            params.insert("page".to_string(), json!(args.page.page));
            params.insert("per_page".to_string(), json!(args.page.page_size));
            insert_optional_string(&mut params, "sha", args.sha.as_deref());
            insert_optional_string(&mut params, "path", args.path.as_deref());
            Ok(PlannedCommand::tool_call(
                "commit_read",
                Value::Object(params),
            ))
        }
        CommitsSubcommand::Get(args) => {
            let mut params = json!({
                "method": "get",
                "owner": args.owner,
                "repo": args.repo,
                "sha": args.sha
            });
            if args.include_diff {
                params["include_diff"] = json!(true);
            }
            Ok(PlannedCommand::tool_call("commit_read", params))
        }
        CommitsSubcommand::Compare(args) => Ok(PlannedCommand::tool_call(
            "commit_read",
            json!({"method":"compare","owner": args.target.owner, "repo": args.target.repo,
                "base": args.base, "head": args.head}),
        )),
        CommitsSubcommand::Status(args) => {
            let mut p = repo_params("get_status", &args.target);
            p.insert("ref".into(), json!(args.git_ref));
            insert_optional_u64(&mut p, "wait_seconds", args.wait_seconds.map(u64::from));
            Ok(PlannedCommand::tool_call("commit_read", p.into()))
        }
        CommitsSubcommand::StatusCreate(args) => {
            let mut params = Map::new();
            params.insert("method".into(), json!("create_status"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("sha".to_string(), json!(args.sha));
            params.insert("state".to_string(), json!(args.state));
            insert_optional_string(&mut params, "context", args.context.as_deref());
            insert_optional_string(&mut params, "description", args.description.as_deref());
            insert_optional_string(&mut params, "target_url", args.target_url.as_deref());
            Ok(PlannedCommand::tool_call(
                "commit_write",
                Value::Object(params),
            ))
        }
    }
}

fn plan_pulls(command: &PullsCommand) -> Result<PlannedCommand> {
    match &command.command {
        PullsSubcommand::Commits(args) => Ok(PlannedCommand::tool_call(
            "pull_request_read",
            json!({"method": "get_commits", "owner": args.target.owner, "repo": args.target.repo,
                "pull_number": args.target.index, "page": args.page.page, "per_page": args.page.page_size}),
        )),
        PullsSubcommand::ByBranches(args) => Ok(PlannedCommand::tool_call(
            "pull_request_read",
            json!({"method": "get_by_branches", "owner": args.target.owner, "repo": args.target.repo,
                "base": args.base, "head": args.head}),
        )),
        PullsSubcommand::ByCommit(args) => Ok(PlannedCommand::tool_call(
            "pull_request_read",
            json!({"method": "get_by_commit", "owner": args.target.owner, "repo": args.target.repo,
                "sha": args.sha}),
        )),
        PullsSubcommand::ReviewerCandidates(args) => Ok(PlannedCommand::tool_call(
            "pull_request_read",
            json!({"method": "get_reviewer_candidates", "owner": args.owner, "repo": args.repo}),
        )),
        PullsSubcommand::Comments(args) => Ok(PlannedCommand::tool_call(
            "pull_request_read",
            json!({
            "method":"get_comments", "owner":args.target.owner,"repo":args.target.repo,
            "pull_number":args.target.index,"page":args.page.page,"per_page":args.page.page_size}),
        )),
        PullsSubcommand::Status(args) => {
            let mut params = json!({"method":"get_status","owner":args.target.owner,"repo":args.target.repo,"pull_number":args.target.index});
            if let Some(v) = args.wait_seconds {
                params["wait_seconds"] = json!(v);
            }
            Ok(PlannedCommand::tool_call("pull_request_read", params))
        }
        PullsSubcommand::List(args) => {
            let mut params = Map::new();
            params.insert("owner".to_string(), json!(args.owner));
            params.insert("repo".to_string(), json!(args.repo));
            params.insert("state".to_string(), json!(args.state));
            params.insert("page".to_string(), json!(args.page.page));
            params.insert("per_page".to_string(), json!(args.page.page_size));
            if let Some(sort) = &args.sort {
                params.insert("sort".to_string(), json!(sort));
            }
            if let Some(milestone) = args.milestone {
                params.insert("milestone".to_string(), json!(milestone));
            }
            Ok(PlannedCommand::tool_call(
                "list_pull_requests",
                Value::Object(params),
            ))
        }
        PullsSubcommand::Create(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("create"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("head".to_string(), json!(args.head));
            params.insert("base".to_string(), json!(args.base));
            params.insert("title".to_string(), json!(args.title));
            insert_optional_string(&mut params, "body", args.body.as_deref());
            insert_labels(&mut params, &args.label_ids, &args.label_names);
            insert_optional_string_list(&mut params, "assignees", &args.assignees);
            insert_optional_u64(&mut params, "milestone", args.milestone);
            insert_optional_string_list(&mut params, "reviewers", &args.reviewers);
            insert_optional_string_list(&mut params, "team_reviewers", &args.team_reviewers);
            insert_optional_string(&mut params, "deadline", args.deadline.as_deref());
            if args.draft {
                params.insert("draft".to_string(), json!(true));
            }
            Ok(PlannedCommand::tool_call(
                "pull_request_write",
                Value::Object(params),
            ))
        }
        PullsSubcommand::Update(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("update"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("pull_number".to_string(), json!(args.target.index));
            insert_optional_string(&mut params, "title", args.title.as_deref());
            insert_optional_string(&mut params, "body", args.body.as_deref());
            insert_optional_string(&mut params, "state", args.state.as_deref());
            insert_optional_string(&mut params, "base", args.base.as_deref());
            if args.assignees.len() == 1 {
                params.insert("assignee".to_string(), json!(args.assignees[0]));
            } else {
                insert_optional_string_list(&mut params, "assignees", &args.assignees);
            }
            insert_labels(&mut params, &args.label_ids, &args.label_names);
            insert_optional_u64(&mut params, "milestone", args.milestone);
            insert_optional_string(&mut params, "deadline", args.deadline.as_deref());
            if args.remove_deadline {
                params.insert("remove_deadline".to_string(), json!(true));
            }
            insert_optional_bool(
                &mut params,
                "allow_maintainer_edit",
                args.allow_maintainer_edit,
            );
            insert_optional_bool(&mut params, "draft", args.draft);
            Ok(PlannedCommand::tool_call(
                "pull_request_write",
                Value::Object(params),
            ))
        }
        PullsSubcommand::Merge(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("merge"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("pull_number".to_string(), json!(args.target.index));
            if let Some(merge_style) = &args.merge_style {
                params.insert("merge_style".to_string(), json!(merge_style.as_api_value()));
            }
            insert_optional_string(&mut params, "title", args.title.as_deref());
            insert_optional_string(&mut params, "message", args.message.as_deref());
            insert_optional_string(
                &mut params,
                "head_commit_id",
                args.head_commit_id.as_deref(),
            );
            if args.delete_branch {
                params.insert("delete_branch".to_string(), json!(true));
            }
            if args.force_merge {
                params.insert("force_merge".to_string(), json!(true));
            }
            if args.merge_when_checks_succeed {
                params.insert("merge_when_checks_succeed".to_string(), json!(true));
            }
            Ok(PlannedCommand::tool_call(
                "pull_request_write",
                Value::Object(params),
            ))
        }
        PullsSubcommand::Get(args) => Ok(PlannedCommand::tool_call(
            "pull_request_read",
            json!({
                "owner": args.owner,
                "repo": args.repo,
                "pull_number": args.index,
                "method": "get"
            }),
        )),
        PullsSubcommand::Reviews(args) => Ok(PlannedCommand::tool_call(
            "pull_request_read",
            json!({
                "owner": args.owner,
                "repo": args.repo,
                "pull_number": args.index,
                "method": "get_reviews"
            }),
        )),
        PullsSubcommand::ReviewGet(args) => Ok(PlannedCommand::tool_call(
            "pull_request_read",
            json!({
                "owner": args.target.owner,
                "repo": args.target.repo,
                "pull_number": args.target.index,
                "review_id": args.review_id,
                "method": "get_review"
            }),
        )),
        PullsSubcommand::ReviewersAdd(args) => Ok(PlannedCommand::tool_call(
            "pull_request_write",
            json!({
                "method": "add_reviewers",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "pull_number": args.target.index,
                "reviewers": args.reviewers
            }),
        )),
        PullsSubcommand::ReviewersRemove(args) => Ok(PlannedCommand::tool_call(
            "pull_request_write",
            json!({
                "method": "remove_reviewers",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "pull_number": args.target.index,
                "reviewers": args.reviewers
            }),
        )),
        PullsSubcommand::ReviewCreate(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("create"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("pull_number".to_string(), json!(args.target.index));
            params.insert("body".to_string(), json!(args.body));
            insert_optional_string(&mut params, "commit_id", args.commit_id.as_deref());
            Ok(PlannedCommand::tool_call(
                "pull_request_review_write",
                Value::Object(params),
            ))
        }
        PullsSubcommand::ReviewSubmit(args) => Ok(PlannedCommand::tool_call(
            "pull_request_review_write",
            json!({
                "method": "submit",
                "owner": args.target.target.owner,
                "repo": args.target.target.repo,
                "pull_number": args.target.target.index,
                "review_id": args.target.review_id,
                "state": args.state.as_api_value(),
                "body": args.body
            }),
        )),
        PullsSubcommand::ReviewDelete(args) => {
            require_yes(args.yes, "删除 pull request review")?;
            Ok(PlannedCommand::tool_call(
                "pull_request_review_write",
                json!({
                    "method": "delete",
                    "owner": args.target.target.owner,
                    "repo": args.target.target.repo,
                    "pull_number": args.target.target.index,
                    "review_id": args.target.review_id
                }),
            ))
        }
        PullsSubcommand::ReviewDismiss(args) => Ok(PlannedCommand::tool_call(
            "pull_request_review_write",
            json!({
                "method": "dismiss",
                "owner": args.target.target.owner,
                "repo": args.target.target.repo,
                "pull_number": args.target.target.index,
                "review_id": args.target.review_id,
                "message": args.message
            }),
        )),
        PullsSubcommand::ReviewCommentReply(args) => Ok(PlannedCommand::tool_call(
            "pull_request_review_write",
            json!({
                "method": "reply_comment",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "pull_number": args.target.index,
                "comment_id": args.comment_id,
                "body": args.body
            }),
        )),
        PullsSubcommand::ReviewThreadResolve(args) => Ok(PlannedCommand::tool_call(
            "pull_request_review_write",
            json!({
                "method": "resolve_thread",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "comment_id": args.comment_id
            }),
        )),
        PullsSubcommand::ReviewThreadUnresolve(args) => Ok(PlannedCommand::tool_call(
            "pull_request_review_write",
            json!({
                "method": "unresolve_thread",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "comment_id": args.comment_id
            }),
        )),
        PullsSubcommand::Diff(args) => {
            let mut p = json!({"method":"get_diff","owner":args.target.owner,"repo":args.target.repo,"pull_number":args.target.index});
            if args.binary {
                p["binary"] = json!(true);
            }
            if let Some(path) = &args.path {
                p["path"] = json!(path);
            }
            Ok(PlannedCommand::tool_call("pull_request_read", p))
        }
        PullsSubcommand::ReviewComments(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("get_review_comments"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("pull_number".to_string(), json!(args.target.index));
            insert_optional_u64(&mut params, "review_id", args.review_id);
            Ok(with_optional_comment_filter(
                PlannedCommand::tool_call("pull_request_read", Value::Object(params)),
                &args.filter.comment_ids,
            ))
        }
    }
}

fn with_optional_comment_filter(planned: PlannedCommand, comment_ids: &[u64]) -> PlannedCommand {
    if comment_ids.is_empty() {
        return planned;
    }

    match planned {
        PlannedCommand::ToolCall {
            tool,
            params,
            filter: None,
        } => PlannedCommand::filtered_tool_call(
            tool,
            params,
            ResultFilter::comment_ids(comment_ids.to_vec()),
        ),
        other => other,
    }
}

fn plan_actions(command: &ActionsCommand) -> Result<PlannedCommand> {
    match &command.command {
        ActionsSubcommand::RunDelete(a) => {
            require_yes(a.yes, "删除工作流运行记录")?;
            let mut p = repo_params("delete_run", &a.args.target);
            p.insert("run_id".into(), json!(a.args.run_id));
            Ok(PlannedCommand::tool_call("actions_run_write", p.into()))
        }
        ActionsSubcommand::Workflows(args) => Ok(PlannedCommand::tool_call(
            "actions_run_read",
            json!({
                "method": "list_workflows",
                "owner": args.owner,
                "repo": args.repo
            }),
        )),
        ActionsSubcommand::Runs(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("list_runs"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("page".to_string(), json!(args.page.page));
            params.insert("per_page".to_string(), json!(args.page.page_size));
            insert_optional_string(&mut params, "status", args.status.as_deref());
            insert_optional_string(&mut params, "branch", args.branch.as_deref());
            insert_optional_string(&mut params, "head_sha", args.head_sha.as_deref());
            Ok(PlannedCommand::tool_call(
                "actions_run_read",
                Value::Object(params),
            ))
        }
        ActionsSubcommand::Jobs(args) => {
            let mut params = Map::new();
            params.insert(
                "method".to_string(),
                json!(if args.run_id.is_some() {
                    "list_run_jobs"
                } else {
                    "list_jobs"
                }),
            );
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("page".to_string(), json!(args.page.page));
            params.insert("per_page".to_string(), json!(args.page.page_size));
            if let Some(run_id) = args.run_id {
                params.insert("run_id".to_string(), json!(run_id));
            }
            insert_optional_string(&mut params, "status", args.status.as_deref());
            Ok(PlannedCommand::tool_call(
                "actions_run_read",
                Value::Object(params),
            ))
        }
        ActionsSubcommand::Job(args) => Ok(PlannedCommand::tool_call(
            "actions_run_read",
            json!({
                "method": "get_job",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "job_id": args.job_id
            }),
        )),
        ActionsSubcommand::LogPreview(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("get_job_log_preview"));
            insert_optional_string(&mut params, "pattern", args.pattern.as_deref());
            insert_optional_u64(&mut params, "context_lines", args.context_lines);
            insert_optional_u64(&mut params, "offset", args.offset);
            params.insert("owner".to_string(), json!(args.owner));
            params.insert("repo".to_string(), json!(args.repo));
            params.insert("job_id".to_string(), json!(args.job_id));
            if let Some(tail_lines) = args.tail_lines {
                params.insert("tail_lines".to_string(), json!(tail_lines));
            }
            if let Some(max_bytes) = args.max_bytes {
                params.insert("max_bytes".to_string(), json!(max_bytes));
            }
            Ok(PlannedCommand::tool_call(
                "actions_run_read",
                Value::Object(params),
            ))
        }
        ActionsSubcommand::Dispatch(args) => {
            let mut params = Map::new();
            params.insert("method".to_string(), json!("dispatch_workflow"));
            params.insert("owner".to_string(), json!(args.target.owner));
            params.insert("repo".to_string(), json!(args.target.repo));
            params.insert("workflow_id".to_string(), json!(args.workflow_id));
            params.insert("ref".to_string(), json!(args.git_ref));
            if let Some(inputs) = &args.inputs {
                params.insert(
                    "inputs".to_string(),
                    parse_json_object_input(inputs, "workflow inputs")?,
                );
            }
            Ok(PlannedCommand::tool_call(
                "actions_run_write",
                Value::Object(params),
            ))
        }
        ActionsSubcommand::Cancel(args) => Ok(PlannedCommand::tool_call(
            "actions_run_write",
            json!({
                "method": "cancel_run",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "run_id": args.run_id
            }),
        )),
        ActionsSubcommand::Rerun(args) => Ok(PlannedCommand::tool_call(
            "actions_run_write",
            json!({
                "method": "rerun_run",
                "owner": args.target.owner,
                "repo": args.target.repo,
                "run_id": args.run_id
            }),
        )),
        ActionsSubcommand::RerunJob(args) => Ok(PlannedCommand::tool_call(
            "actions_run_write",
            json!({"method": "rerun_job", "owner": args.target.target.owner,
                "repo": args.target.target.repo, "run_id": args.target.run_id, "job_id": args.job_id}),
        )),
        ActionsSubcommand::RerunFailedJobs(args) => Ok(PlannedCommand::tool_call(
            "actions_run_write",
            json!({"method": "rerun_failed_jobs", "owner": args.target.owner,
                "repo": args.target.repo, "run_id": args.run_id}),
        )),
        ActionsSubcommand::Approve(args) => Ok(PlannedCommand::tool_call(
            "actions_run_write",
            json!({"method": "approve_run", "owner": args.target.owner,
                "repo": args.target.repo, "run_id": args.run_id}),
        )),
        ActionsSubcommand::WorkflowEnable(args) => Ok(PlannedCommand::tool_call(
            "actions_run_write",
            json!({"method": "enable_workflow", "owner": args.target.owner,
                "repo": args.target.repo, "workflow_id": args.workflow_id}),
        )),
        ActionsSubcommand::WorkflowDisable(args) => Ok(PlannedCommand::tool_call(
            "actions_run_write",
            json!({"method": "disable_workflow", "owner": args.target.owner,
                "repo": args.target.repo, "workflow_id": args.workflow_id}),
        )),
    }
}

fn plan_resolve(command: &ResolveCommand) -> Result<PlannedCommand> {
    match &command.command {
        ResolveSubcommand::Repo(args) => Ok(PlannedCommand::resolve(resolve_repo_url(&args.url)?)),
        ResolveSubcommand::Issue(args) => {
            Ok(PlannedCommand::resolve(resolve_issue_url(&args.url)?))
        }
        ResolveSubcommand::Pull(args) => Ok(PlannedCommand::resolve(resolve_pull_url(&args.url)?)),
    }
}

fn plan_mcp(command: &McpCommand) -> Result<PlannedCommand> {
    match &command.command {
        McpSubcommand::Call(args) => Ok(PlannedCommand::tool_call(
            &args.tool_name,
            parse_json_input(&args.params)?,
        )),
    }
}

fn insert_optional_string(target: &mut Map<String, Value>, key: &str, value: Option<&str>) {
    if let Some(value) = value {
        target.insert(key.to_string(), json!(value));
    }
}

fn insert_optional_u64(target: &mut Map<String, Value>, key: &str, value: Option<u64>) {
    if let Some(value) = value {
        target.insert(key.to_string(), json!(value));
    }
}

fn insert_optional_bool(target: &mut Map<String, Value>, key: &str, value: Option<bool>) {
    if let Some(value) = value {
        target.insert(key.to_string(), json!(value));
    }
}

fn insert_optional_string_list(target: &mut Map<String, Value>, key: &str, values: &[String]) {
    if !values.is_empty() {
        target.insert(key.to_string(), json!(values));
    }
}

fn labels(ids: &[u64], names: &[String]) -> Vec<Value> {
    ids.iter()
        .copied()
        .map(Value::from)
        .chain(names.iter().map(|v| json!(v)))
        .collect()
}

fn insert_labels(p: &mut Map<String, Value>, ids: &[u64], names: &[String]) {
    if !ids.is_empty() || !names.is_empty() {
        p.insert("labels".into(), Value::Array(labels(ids, names)));
    }
}

fn require_yes(confirmed: bool, action: &str) -> Result<()> {
    if confirmed {
        Ok(())
    } else {
        bail!("危险操作需要显式传入 --yes 后才会执行: {action}");
    }
}

fn parse_json_input(raw: &str) -> Result<Value> {
    let source = if let Some(path) = raw.strip_prefix('@') {
        fs::read_to_string(path).with_context(|| format!("读取 JSON 参数文件失败: {path}"))?
    } else {
        raw.to_string()
    };

    serde_json::from_str(&source).with_context(|| format!("解析 JSON 参数失败: {source}"))
}

fn parse_json_object_input(raw: &str, field: &str) -> Result<Value> {
    let value = parse_json_input(raw)?;
    match value {
        Value::Object(_) => Ok(value),
        _ => bail!("{field} 必须是 JSON 对象"),
    }
}

fn resolve_repo_file_content(args: &RepoFileContentArgs) -> Result<String> {
    match (&args.content, &args.content_file) {
        (Some(content), None) => Ok(content.clone()),
        (None, Some(path)) => {
            fs::read_to_string(path).with_context(|| format!("读取内容文件失败: {path}"))
        }
        (None, None) => bail!("创建或更新仓库文件需要传入 --content 或 --content-file"),
        (Some(_), Some(_)) => bail!("--content 与 --content-file 不能同时传入"),
    }
}

fn resolve_repo_url(url: &str) -> Result<Value> {
    let regex = Regex::new(r#"https?://[^/]+/([^/]+)/([^/]+)/?$"#).unwrap();
    let captures = regex
        .captures(url)
        .ok_or_else(|| anyhow!("无法从 URL 解析仓库坐标: {url}"))?;
    let owner = captures.get(1).unwrap().as_str();
    let repo = captures.get(2).unwrap().as_str().trim_end_matches(".git");
    if repo.is_empty() {
        bail!("URL 中缺少仓库名: {url}");
    }
    Ok(json!({
        "owner": owner,
        "repo": repo
    }))
}

fn resolve_issue_url(url: &str) -> Result<Value> {
    let regex = Regex::new(r#"https?://[^/]+/([^/]+)/([^/]+)/issues/(\d+)/?$"#).unwrap();
    let captures = regex
        .captures(url)
        .ok_or_else(|| anyhow!("无法从 URL 解析 issue 坐标: {url}"))?;
    Ok(json!({
        "owner": captures.get(1).unwrap().as_str(),
        "repo": captures.get(2).unwrap().as_str().trim_end_matches(".git"),
        "index": captures.get(3).unwrap().as_str().parse::<u64>()?
    }))
}

fn resolve_pull_url(url: &str) -> Result<Value> {
    let regex = Regex::new(r#"https?://[^/]+/([^/]+)/([^/]+)/pulls/(\d+)/?$"#).unwrap();
    let captures = regex
        .captures(url)
        .ok_or_else(|| anyhow!("无法从 URL 解析 pull 坐标: {url}"))?;
    Ok(json!({
        "owner": captures.get(1).unwrap().as_str(),
        "repo": captures.get(2).unwrap().as_str().trim_end_matches(".git"),
        "index": captures.get(3).unwrap().as_str().parse::<u64>()?
    }))
}
