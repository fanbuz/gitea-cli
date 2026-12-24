use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};

#[derive(Debug, Clone, Args)]
pub struct RepoUpdateArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 仓库更新字段，使用 JSON 对象或 @文件
    #[arg(long)]
    options: Option<String>,
    /// 替换全部主题，可重复传入
    #[arg(long = "topic", conflicts_with = "clear_topics")]
    topics: Vec<String>,
    /// 清空全部主题
    #[arg(long)]
    clear_topics: bool,
}

#[derive(Debug, Clone, Args)]
pub struct BranchGetArgs {
    #[command(flatten)]
    pub target: RepoTargetArgs,
    /// 分支名
    #[arg(long)]
    pub branch: String,
}

#[derive(Debug, Clone, Args)]
pub struct RuleArgs {
    #[command(flatten)]
    target: RepoTargetArgs,
    /// 分支名称或匹配模式
    #[arg(long)]
    rule_name: String,
}

#[derive(Debug, Clone, Args)]
pub struct RuleCreateArgs {
    #[command(flatten)]
    pub rule: RuleArgs,
    /// 保护规则字段，使用 JSON 对象或 @文件
    #[arg(long)]
    pub options: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct RuleUpdateArgs {
    #[command(flatten)]
    pub rule: RuleArgs,
    /// 保护规则字段，使用 JSON 对象或 @文件
    #[arg(long)]
    pub options: String,
}

#[derive(Debug, Clone, Args)]
pub struct Confirm<T: Args> {
    #[command(flatten)]
    pub args: T,
    /// 确认执行删除操作
    #[arg(long)]
    pub yes: bool,
}

impl RepoUpdateArgs {
    pub fn plan(&self) -> Result<PlannedCommand> {
        let mut p = repo_params("update", &self.target);
        if let Some(raw) = &self.options {
            p.insert("options".into(), parse_json_object_input(raw, "--options")?);
        }
        if self.clear_topics || !self.topics.is_empty() {
            p.insert("topics".into(), json!(self.topics));
        } else if p
            .get("options")
            .and_then(Value::as_object)
            .is_none_or(Map::is_empty)
        {
            bail!("至少指定 --options、--topic 或 --clear-topics 之一");
        }
        Ok(PlannedCommand::tool_call("repo_write", p.into()))
    }
}

impl RuleArgs {
    pub fn plan(&self, tool: &str, method: &str, options: Option<&str>) -> Result<PlannedCommand> {
        let mut p = repo_params(method, &self.target);
        p.insert("rule_name".into(), json!(self.rule_name));
        if let Some(raw) = options {
            let fields = parse_json_object_input(raw, "--options")?;
            if method == "update_branch_protection" && fields.as_object().is_some_and(Map::is_empty)
            {
                bail!("更新分支保护规则需要非空的 --options");
            }
            p.insert("options".into(), fields);
        }
        Ok(PlannedCommand::tool_call(tool, p.into()))
    }
}

#[derive(Debug, Clone, Args)]
pub struct ReleaseUpdateArgs {
    #[command(flatten)]
    release: ReleaseTargetArgs,
    /// 新的标签名
    #[arg(long)]
    tag: Option<String>,
    /// 新标题
    #[arg(long)]
    title: Option<String>,
    /// 目标分支、标签或提交
    #[arg(long)]
    target: Option<String>,
    /// 新正文，空字符串不会修改正文
    #[arg(long)]
    body: Option<String>,
    /// 是否为草稿
    #[arg(long)]
    draft: Option<bool>,
    /// 是否为预发布版本
    #[arg(long)]
    pre_release: Option<bool>,
}

impl ReleaseTargetArgs {
    fn params(&self, method: &str) -> Map<String, Value> {
        Map::from_iter([
            ("method".into(), json!(method)),
            ("owner".into(), json!(self.owner)),
            ("repo".into(), json!(self.repo)),
            ("id".into(), json!(self.id)),
        ])
    }
}

impl ReleaseUpdateArgs {
    pub fn plan(&self) -> Result<PlannedCommand> {
        let mut p = self.release.params("update");
        let initial = p.len();
        for (key, value) in [
            ("tag_name", &self.tag),
            ("title", &self.title),
            ("target", &self.target),
            ("body", &self.body),
        ] {
            insert_optional_string(&mut p, key, value.as_deref().filter(|s| !s.is_empty()));
        }
        insert_optional_bool(&mut p, "is_draft", self.draft);
        insert_optional_bool(&mut p, "is_pre_release", self.pre_release);
        if p.len() == initial {
            bail!("更新 release 至少需要一个非空字段或布尔选项");
        }
        Ok(PlannedCommand::tool_call("release_write", p.into()))
    }
}

#[derive(Debug, Clone, Args)]
pub struct UploadArgs<T: Args> {
    #[command(flatten)]
    pub target: T,
    /// 本地文件路径
    #[arg(long)]
    file: PathBuf,
    /// 上传文件名，默认取本地文件名
    #[arg(long)]
    name: Option<String>,
}

impl<T: Args> UploadArgs<T> {
    pub fn insert_file(&self, p: &mut Map<String, Value>) -> Result<()> {
        let path = &self.file;
        let name = self
            .name
            .as_deref()
            .or_else(|| path.file_name()?.to_str())
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| anyhow!("请用 --name 指定有效文件名"))?;
        let context = || format!("读取上传文件失败: {}", path.display());
        let metadata = fs::metadata(path).with_context(context)?;
        if !metadata.is_file() {
            bail!("上传路径不是普通文件: {}", path.display());
        }
        // 先按大小拦截，避免把超限的大文件整个读入内存。
        crate::mcp::ensure_request_size(metadata.len().div_ceil(3) * 4)?;
        let bytes = fs::read(path).with_context(context)?;
        p.insert("name".into(), json!(name));
        p.insert("content".into(), Value::String(STANDARD.encode(bytes)));
        Ok(())
    }
}

#[derive(Debug, Clone, Args)]
pub struct AssetArgs {
    #[command(flatten)]
    release: ReleaseTargetArgs,
    /// Release 附件 ID
    #[arg(long, alias = "asset-id")]
    attachment_id: u64,
}

impl AssetArgs {
    fn params(&self, method: &str) -> Map<String, Value> {
        let mut p = self.release.params(method);
        p.insert("attachment_id".into(), json!(self.attachment_id));
        p
    }
}

#[derive(Debug, Clone, Subcommand)]
pub enum Assets {
    /// 列出发布附件
    List {
        #[command(flatten)]
        release: ReleaseTargetArgs,
        /// 页码
        #[arg(long)]
        page: Option<u64>,
        /// 每页条数
        #[arg(long)]
        page_size: Option<u64>,
    },
    /// 读取附件信息
    Get(AssetArgs),
    /// 下载发布附件
    Download {
        #[command(flatten)]
        asset: AssetArgs,
        /// 写入指定路径，省略时返回内联结果
        #[arg(long)]
        output_path: Option<String>,
    },
    /// 上传发布附件
    Upload(UploadArgs<ReleaseTargetArgs>),
    /// 删除发布附件
    Delete(Confirm<AssetArgs>),
}

impl Assets {
    pub fn plan(&self) -> Result<PlannedCommand> {
        let (tool, p) = match self {
            Self::List {
                release,
                page,
                page_size,
            } => {
                let mut p = release.params("list_assets");
                insert_optional_u64(&mut p, "page", *page);
                insert_optional_u64(&mut p, "per_page", *page_size);
                ("release_read", p)
            }
            Self::Get(a) => ("release_read", a.params("get_asset")),
            Self::Download { asset, output_path } => {
                let mut p = asset.params("download_asset");
                insert_optional_string(&mut p, "output_path", output_path.as_deref());
                ("release_read", p)
            }
            Self::Upload(a) => {
                let mut p = a.target.params("upload_asset");
                a.insert_file(&mut p)?;
                ("release_write", p)
            }
            Self::Delete(a) => {
                require_yes(a.yes, "删除发布附件")?;
                ("release_write", a.args.params("delete_asset"))
            }
        };
        Ok(PlannedCommand::tool_call(tool, p.into()))
    }
}
