//! CLI 入口：`bwiki-scraper` 二进制。
//!
//! 提供 `all` / `characters` / `light-cones` / `relic-sets` / `one` 子命令。

use anyhow::Context;
use bwiki_scraper::{crawl_all, crawl_kind, crawl_one, CrawlOptions, EntityKind, WikiClient};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "bwiki-scraper")]
#[command(about = "崩坏：星穹铁道 BWIKI 爬虫 — 抓取角色/光锥/遗器详情", long_about = None)]
struct Cli {
    /// 输出目录（默认 ./data）
    #[arg(long, default_value = "data")]
    output: PathBuf,

    /// 增量模式：revid 未变则跳过已抓取条目
    #[arg(long)]
    resume: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 抓取全部三类实体并生成 catalog.json
    All,
    /// 仅抓取角色
    Characters,
    /// 仅抓取光锥
    LightCones,
    /// 仅抓取遗器套装
    RelicSets,
    /// 抓取单个条目（调试用）
    One {
        /// 实体类型：character / light-cone / relic-set
        #[arg(long)]
        kind: EntityKindArg,
        /// Wiki 页面标题（中文）
        #[arg(long)]
        title: String,
    },
}

#[derive(Clone, clap::ValueEnum)]
enum EntityKindArg {
    Character,
    LightCone,
    RelicSet,
}

impl From<EntityKindArg> for EntityKind {
    fn from(v: EntityKindArg) -> Self {
        match v {
            EntityKindArg::Character => EntityKind::Character,
            EntityKindArg::LightCone => EntityKind::LightCone,
            EntityKindArg::RelicSet => EntityKind::RelicSet,
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let client = WikiClient::new().context("初始化 WikiClient 失败")?;
    let options = CrawlOptions {
        data_dir: cli.output,
        resume: cli.resume,
    };

    match cli.command {
        Commands::All => {
            let catalog = crawl_all(&client, &options)
                .await
                .context("全量抓取失败")?;
            println!(
                "完成：角色 {}，光锥 {}，遗器 {}",
                catalog.characters.len(),
                catalog.light_cones.len(),
                catalog.relic_sets.len()
            );
        }
        Commands::Characters => {
            let n = crawl_kind(&client, EntityKind::Character, &options)
                .await
                .context("角色抓取失败")?
                .len();
            println!("完成：{n} 个角色");
        }
        Commands::LightCones => {
            let n = crawl_kind(&client, EntityKind::LightCone, &options)
                .await
                .context("光锥抓取失败")?
                .len();
            println!("完成：{n} 个光锥");
        }
        Commands::RelicSets => {
            let n = crawl_kind(&client, EntityKind::RelicSet, &options)
                .await
                .context("遗器抓取失败")?
                .len();
            println!("完成：{n} 套遗器");
        }
        Commands::One { kind, title } => {
            let entry = crawl_one(&client, kind.into(), &title, &options)
                .await
                .with_context(|| format!("抓取单页失败: {title}"))?;
            println!("已写入：{} ({})", entry.name, entry.slug);
        }
    }

    Ok(())
}
