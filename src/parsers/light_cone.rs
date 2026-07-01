//! 光锥详情页解析器。
//!
//! 对应 BWIKI 光锥模板，主要区块：
//! - `基本信息` → profile + passive
//! - `详细属性` → base_stats.level_rows
//! - `晋阶材料` → ascension_materials
//! - `光锥故事` → story

use crate::client::ParsedPage;
use crate::error::{Result, ScraperError};
use crate::models::{AscensionTier, LightConeBaseStats, LightConeDetail, LightConePassive};
use crate::parsers::base::ParseContext;
use crate::utils::{
    clean_text, extract_character_link_titles, first_wikitable_in_section, parse_html,
    parse_kv_wikitable, parse_material_cell, parse_wikitable, section_elements_by_heading,
};
use scraper::{Html, Selector};
use std::collections::HashMap;

/// 解析光锥详情页 HTML。
pub fn parse_light_cone(page: ParsedPage) -> Result<LightConeDetail> {
    let ctx = ParseContext::new(page);
    let doc = parse_html(&ctx.page.html);
    let title = ctx.page.title.clone();

    let (profile, passive) = parse_profile_and_passive(&doc, &title)?;
    let base_stats = parse_light_cone_stats(&doc, &title)?;
    let ascension_materials = parse_light_cone_materials(&doc);
    let story = parse_light_cone_story(&doc);
    let related_characters = parse_related_characters(&doc);

    Ok(LightConeDetail {
        meta: ctx.build_meta(None),
        profile,
        base_stats,
        passive,
        ascension_materials,
        story,
        related_characters,
    })
}

fn parse_profile_and_passive(
    doc: &Html,
    title: &str,
) -> Result<(HashMap<String, String>, LightConePassive)> {
    let section = section_elements_by_heading(doc, "基本信息").ok_or_else(|| {
        ScraperError::parse(title, "找不到基本信息区块")
    })?;
    let table = first_wikitable_in_section(&section).ok_or_else(|| {
        ScraperError::parse(title, "基本信息无 wikitable")
    })?;

    let profile = parse_kv_wikitable(table);

    let passive_name = profile
        .get("技能名称")
        .cloned()
        .unwrap_or_else(|| "未知".to_string());
    let passive_desc = profile
        .get("技能效果")
        .cloned()
        .unwrap_or_default();

    // 从技能效果文本中提取叠影等级数值（36%/42%/... 形式）
    let superimposition_levels = extract_superimposition_tiers(&passive_desc);

    let passive = LightConePassive {
        name: passive_name,
        description: passive_desc,
        superimposition_levels,
    };

    Ok((profile, passive))
}

/// 从被动描述中提取 `a/b/c/d/e%` 形式的叠影数值组。
fn extract_superimposition_tiers(desc: &str) -> Vec<String> {
    let mut tiers = Vec::new();
    for part in desc.split('%') {
        if let Some(num) = part.rsplit('/').next() {
            let n = num.trim().trim_start_matches('/').trim();
            if n.parse::<f64>().is_ok() {
                tiers.push(format!("{n}%"));
            }
        }
    }
    // 更可靠：匹配 span 中的 36%/42%/48%/54%/60% 模式
    if tiers.is_empty() {
        let re_like: Vec<&str> = desc
            .split(|c: char| !c.is_ascii_digit() && c != '.' && c != '/')
            .filter(|s| s.contains('/'))
            .collect();
        for s in re_like {
            let parts: Vec<_> = s.split('/').collect();
            if parts.len() >= 5 {
                tiers.push(s.to_string());
                break;
            }
        }
    }
    tiers
}

fn parse_light_cone_stats(doc: &Html, title: &str) -> Result<LightConeBaseStats> {
    let section = section_elements_by_heading(doc, "详细属性").ok_or_else(|| {
        ScraperError::parse(title, "找不到详细属性区块")
    })?;
    let table = first_wikitable_in_section(&section).ok_or_else(|| {
        ScraperError::parse(title, "详细属性无 wikitable")
    })?;

    let level_rows = parse_wikitable(table)?;

    // summary 来自基本信息中的满级/基础属性
    let mut summary = HashMap::new();
    if let Some(section) = section_elements_by_heading(doc, "基本信息") {
        if let Some(table) = first_wikitable_in_section(&section) {
            summary = parse_kv_wikitable(table);
        }
    }

    Ok(LightConeBaseStats {
        level_rows,
        summary,
    })
}

fn parse_light_cone_materials(doc: &Html) -> Vec<AscensionTier> {
    let Some(section) = section_elements_by_heading(doc, "晋阶材料") else {
        return Vec::new();
    };
    let Some(table) = first_wikitable_in_section(&section) else {
        return Vec::new();
    };

    let tr_sel = Selector::parse("tr").unwrap();
    let th_sel = Selector::parse("th").unwrap();
    let td_sel = Selector::parse("td").unwrap();
    let mut tiers = Vec::new();

    for row in table.select(&tr_sel) {
        let th = row.select(&th_sel).next();
        let tds: Vec<_> = row.select(&td_sel).collect();
        if let Some(th) = th {
            let label = clean_text(&th.text().collect::<String>());
            if !label.is_empty() && !tds.is_empty() {
                for td in tds {
                    let materials = parse_material_cell(td);
                    if !materials.is_empty() {
                        tiers.push(AscensionTier {
                            tiers: vec![label.clone()],
                            materials,
                        });
                    }
                }
            }
        }
    }
    tiers
}

fn parse_light_cone_story(doc: &Html) -> Option<String> {
    section_elements_by_heading(doc, "光锥故事").map(|section| {
        section
            .iter()
            .map(|el| clean_text(&el.text().collect::<String>()))
            .collect::<Vec<_>>()
            .join("\n")
    })
}

fn parse_related_characters(doc: &Html) -> Vec<String> {
    section_elements_by_heading(doc, "搭配推荐")
        .or_else(|| section_elements_by_heading(doc, "相关角色"))
        .map(|section| {
            section
                .iter()
                .flat_map(|el| extract_character_link_titles(*el))
                .collect()
        })
        .unwrap_or_default()
}
