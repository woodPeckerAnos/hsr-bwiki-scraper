//! 遗器套装详情页解析器。
//!
//! 对应 BWIKI 遗器套装模板：
//! - `基本信息` → profile + effects (2pc/4pc)
//! - `遗器来历` → lore（tab 面板）
//! - `搭配推荐` → related_characters

use crate::client::ParsedPage;
use crate::error::{Result, ScraperError};
use crate::models::{LoreEntry, RelicEffects, RelicSetDetail};
use crate::parsers::base::ParseContext;
use crate::utils::{
    clean_text, extract_character_link_titles, first_wikitable_in_section, parse_html,
    parse_kv_wikitable, section_elements_by_heading,
};
use scraper::{Html, Selector};

/// 解析遗器套装详情页 HTML。
pub fn parse_relic_set(page: ParsedPage) -> Result<RelicSetDetail> {
    let ctx = ParseContext::new(page);
    let doc = parse_html(&ctx.page.html);
    let title = ctx.page.title.clone();

    let (profile, effects) = parse_relic_profile_and_effects(&doc, &title)?;
    let lore = parse_relic_lore(&doc);
    let related_characters = parse_relic_related(&doc);

    Ok(RelicSetDetail {
        meta: ctx.build_meta(None),
        profile,
        effects,
        lore,
        related_characters,
    })
}

fn parse_relic_profile_and_effects(
    doc: &Html,
    title: &str,
) -> Result<(std::collections::HashMap<String, String>, RelicEffects)> {
    let section = section_elements_by_heading(doc, "基本信息").ok_or_else(|| {
        ScraperError::parse(title, "找不到基本信息区块")
    })?;
    let table = first_wikitable_in_section(&section).ok_or_else(|| {
        ScraperError::parse(title, "基本信息无 wikitable")
    })?;

    let profile = parse_kv_wikitable(table);

    let two_piece = profile.get("二件套效果").cloned();
    let four_piece = profile.get("四件套效果").cloned();

    Ok((
        profile,
        RelicEffects {
            two_piece,
            four_piece,
        },
    ))
}

fn parse_relic_lore(doc: &Html) -> Vec<LoreEntry> {
    let Some(section) = section_elements_by_heading(doc, "遗器来历") else {
        return Vec::new();
    };

    let mut lore = Vec::new();

    // BWIKI 使用 resp-tabs：ul.resp-tabs-list 中的 tab 标题 + .resp-tab-content
    for el in &section {
        let tab_sel = Selector::parse(".resp-tabs-list li .tab-panel").unwrap();
        let content_sel = Selector::parse(".resp-tab-content").unwrap();

        let titles: Vec<String> = el
            .select(&tab_sel)
            .map(|t| clean_text(&t.text().collect::<String>()))
            .collect();
        let contents: Vec<String> = el
            .select(&content_sel)
            .map(|c| clean_text(&c.text().collect::<String>()))
            .collect();

        for (i, title) in titles.iter().enumerate() {
            if let Some(content) = contents.get(i) {
                if !title.is_empty() && !content.is_empty() {
                    lore.push(LoreEntry {
                        title: title.clone(),
                        content: content.clone(),
                    });
                }
            }
        }
    }

    // 备选：若无 tab 结构，整段文本作为一条 lore
    if lore.is_empty() {
        let text: String = section
            .iter()
            .map(|el| clean_text(&el.text().collect::<String>()))
            .collect::<Vec<_>>()
            .join("\n");
        if text.len() > 50 {
            lore.push(LoreEntry {
                title: "遗器来历".to_string(),
                content: text,
            });
        }
    }

    lore
}

fn parse_relic_related(doc: &Html) -> Vec<String> {
    section_elements_by_heading(doc, "搭配推荐")
        .map(|section| {
            section
                .iter()
                .flat_map(|el| extract_character_link_titles(*el))
                .collect()
        })
        .unwrap_or_default()
}
