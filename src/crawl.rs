//! 抓取调度：发现条目 → 请求页面 → 解析 → 写入 JSON → 更新 catalog。
//!
//! 支持全量/按类型抓取，以及 `--resume` 增量模式（revid 未变则跳过）。

use crate::client::{WikiClient, WIKI_BASE};
use crate::error::Result;
use crate::models::{Catalog, CatalogEntry, EntityKind};
use crate::parsers::{parse_by_kind, ParsedEntity};
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};

/// 抓取配置。
#[derive(Debug, Clone)]
pub struct CrawlOptions {
    /// 输出根目录（默认 `data/`）
    pub data_dir: PathBuf,
    /// 增量模式：已存在且 revid 相同则跳过
    pub resume: bool,
}

impl Default for CrawlOptions {
    fn default() -> Self {
        Self {
            data_dir: PathBuf::from("data"),
            resume: false,
        }
    }
}

/// 抓取指定类型的所有实体。
pub async fn crawl_kind(
    client: &WikiClient,
    kind: EntityKind,
    options: &CrawlOptions,
) -> Result<Vec<CatalogEntry>> {
    let category = kind.category_name();
    let members = client.list_category(category).await?;
    let mut catalog_entries = Vec::new();

    ensure_dir(&options.data_dir.join(kind.output_subdir()))?;

    for member in members {
        // 跳过非主命名空间页面
        if member.title.starts_with("Category:") || member.title.starts_with("模板:") {
            continue;
        }

        match crawl_one(client, kind, &member.title, options).await {
            Ok(entry) => {
                println!("✓ [{}] {}", kind.output_subdir(), entry.name);
                catalog_entries.push(entry);
            }
            Err(e) => {
                eprintln!("✗ [{}] {}: {e}", kind.output_subdir(), member.title);
            }
        }
    }

    Ok(catalog_entries)
}

/// 抓取单个条目（CLI `one` 子命令也使用）。
pub async fn crawl_one(
    client: &WikiClient,
    kind: EntityKind,
    title: &str,
    options: &CrawlOptions,
) -> Result<CatalogEntry> {
    let out_dir = options.data_dir.join(kind.output_subdir());
    ensure_dir(&out_dir)?;

    let slug = crate::client::title_to_slug(title);
    let out_path = out_dir.join(format!("{slug}.json"));

    if options.resume {
        if let Some(existing_rev) = read_existing_rev_id(&out_path)? {
            let page = client.parse_page(title).await?;
            if page.rev_id == Some(existing_rev) {
                println!("  跳过（revid 未变）: {title}");
                return Ok(CatalogEntry {
                    slug,
                    name: title.to_string(),
                    wiki_title: title.to_string(),
                    rev_id: page.rev_id,
                });
            }
        }
    }

    let page = client.parse_page(title).await?;
    let parsed = parse_by_kind(kind, page)?;

    write_entity(&out_path, &parsed)?;

    Ok(CatalogEntry {
        slug: parsed.slug().to_string(),
        name: parsed.name().to_string(),
        wiki_title: parsed.wiki_title().to_string(),
        rev_id: parsed.rev_id(),
    })
}

/// 抓取全部三类实体并写入 catalog.json。
pub async fn crawl_all(client: &WikiClient, options: &CrawlOptions) -> Result<Catalog> {
    ensure_dir(&options.data_dir)?;

    let characters = crawl_kind(client, EntityKind::Character, options).await?;
    let light_cones = crawl_kind(client, EntityKind::LightCone, options).await?;
    let relic_sets = crawl_kind(client, EntityKind::RelicSet, options).await?;

    let catalog = Catalog {
        scraped_at: Utc::now(),
        source: WIKI_BASE.to_string(),
        characters,
        light_cones,
        relic_sets,
    };

    let catalog_path = options.data_dir.join("catalog.json");
    let json = serde_json::to_string_pretty(&catalog)?;
    fs::write(&catalog_path, json)?;

    Ok(catalog)
}

fn write_entity(path: &Path, entity: &ParsedEntity) -> Result<()> {
    let json = match entity {
        ParsedEntity::Character(c) => serde_json::to_string_pretty(c)?,
        ParsedEntity::LightCone(l) => serde_json::to_string_pretty(l)?,
        ParsedEntity::RelicSet(r) => serde_json::to_string_pretty(r)?,
    };
    fs::write(path, json)?;
    Ok(())
}

fn ensure_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path)?;
    Ok(())
}

/// 读取已存在 JSON 文件中的 rev_id（用于 --resume）。
fn read_existing_rev_id(path: &Path) -> Result<Option<u64>> {
    if !path.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(path)?;
    let v: serde_json::Value = serde_json::from_str(&content)?;
    Ok(v.pointer("/meta/rev_id").and_then(|r| r.as_u64()))
}

/// 从 fixture 文件解析（测试用）。
pub fn parse_fixture_html(
    kind: EntityKind,
    title: &str,
    html: &str,
    page_id: Option<u64>,
    rev_id: Option<u64>,
) -> Result<ParsedEntity> {
    let page = crate::client::ParsedPage {
        title: title.to_string(),
        page_id,
        rev_id,
        html: html.to_string(),
    };
    parse_by_kind(kind, page)
}
