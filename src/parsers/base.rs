//! 解析器公共逻辑。
//!
//! 构建 `EntityMeta`、从 Parse 结果初始化解析上下文等。

use crate::client::{title_to_slug, wiki_page_url, ParsedPage, WIKI_BASE};
use crate::models::EntityMeta;
use chrono::Utc;

/// 解析上下文：页面元数据 + HTML。
pub struct ParseContext {
    pub page: ParsedPage,
}

impl ParseContext {
    pub fn new(page: ParsedPage) -> Self {
        Self { page }
    }

    /// 从 Parse API 结果构建通用 EntityMeta。
    pub fn build_meta(&self, name_en: Option<String>) -> EntityMeta {
        EntityMeta {
            name: self.page.title.clone(),
            name_en,
            slug: title_to_slug(&self.page.title),
            wiki_title: self.page.title.clone(),
            wiki_url: wiki_page_url(&self.page.title),
            page_id: self.page.page_id,
            rev_id: self.page.rev_id,
            scraped_at: Utc::now(),
            source: WIKI_BASE.to_string(),
        }
    }
}
