//! 角色详情页解析器。
//!
//! 对应 BWIKI 角色模板页面，按 h2 区块解析：
//! - `属性数据` → base_stats
//! - `角色晋阶材料` → ascension_materials
//! - `星魂` → eidolons
//! - `行迹` → skills
//! - `角色故事` → stories
//! - profile 信息来自页面顶部 wikitable

use crate::client::ParsedPage;
use crate::error::{Result, ScraperError};
use crate::models::{
    AscensionTier, CharacterBaseStats, CharacterDetail, Eidolon, ScalingTable, Skill,
    StatLevelRow, StoryEntry, TraceNode,
};
use crate::parsers::base::ParseContext;
use crate::utils::{
    clean_text, first_wikitable_in_section, list_h2_headings, parse_html, parse_kv_wikitable,
    parse_material_cell, parse_number, parse_wikitable, section_elements_by_heading,
    select_all, table_by_id,
};
use scraper::{Html, Selector};
use std::collections::HashMap;

/// 解析角色详情页 HTML。
pub fn parse_character(page: ParsedPage) -> Result<CharacterDetail> {
    let ctx = ParseContext::new(page);
    let doc = parse_html(&ctx.page.html);
    let title = ctx.page.title.clone();

    let profile = parse_character_profile(&doc)?;
    let base_stats = parse_character_base_stats(&doc, &title)?;
    let ascension_materials = parse_ascension_materials(&doc);
    let eidolons = parse_eidolons(&doc, &title)?;
    let skills = parse_skills(&doc);
    let traces = parse_traces(&doc);
    let stories = parse_stories(&doc);
    let extras = parse_extras(&doc);

    let name_en = profile.get("英文名").cloned();

    Ok(CharacterDetail {
        meta: ctx.build_meta(name_en),
        profile,
        base_stats,
        ascension_materials,
        eidolons,
        skills,
        traces,
        stories,
        extras,
    })
}

fn parse_character_profile(doc: &Html) -> Result<HashMap<String, String>> {
    // 角色 profile 在 id="角色" 或第一个 wikitable
    if let Some(table) = table_by_id(doc, "角色") {
        return Ok(parse_kv_wikitable(table));
    }
    let sel = Selector::parse("table.wikitable").unwrap();
    if let Some(table) = doc.select(&sel).next() {
        return Ok(parse_kv_wikitable(table));
    }
    Ok(HashMap::new())
}

fn parse_character_base_stats(doc: &Html, title: &str) -> Result<CharacterBaseStats> {
    let section = section_elements_by_heading(doc, "属性数据");
    let table = table_by_id(doc, "属性").or_else(|| {
        section
            .as_ref()
            .and_then(|s| first_wikitable_in_section(s))
    });

    let table = table.ok_or_else(|| ScraperError::parse(title, "找不到属性数据表"))?;

    let level_rows = parse_character_stats_table(table);
    let (speed, max_energy) = parse_character_stats_footer(table);

    Ok(CharacterBaseStats {
        level_rows,
        speed,
        max_energy,
    })
}

/// 解析角色「属性数据」专用 wikitable（含双层表头：突破前/突破后）。
fn parse_character_stats_table(table: scraper::ElementRef<'_>) -> Vec<StatLevelRow> {
    let tr_sel = Selector::parse("tr").unwrap();
    let td_sel = Selector::parse("td").unwrap();
    let th_sel = Selector::parse("th").unwrap();
    let mut rows = Vec::new();

    for row in table.select(&tr_sel) {
        let tds: Vec<_> = row.select(&td_sel).collect();
        if tds.is_empty() {
            continue;
        }

        let th_level = row
            .select(&th_sel)
            .next()
            .map(|th| clean_text(&th.text().collect::<String>()));

        let (level, stat_tds): (u32, Vec<_>) = if let Some(th_text) = th_level {
            if let Ok(level) = th_text.parse::<u32>() {
                (level, tds)
            } else {
                continue;
            }
        } else {
            let first = clean_text(&tds[0].text().collect::<String>());
            if let Ok(level) = first.parse::<u32>() {
                (level, tds[1..].to_vec())
            } else {
                continue;
            }
        };

        let values: Vec<Option<f64>> = stat_tds
            .iter()
            .map(|td| parse_number(&clean_text(&td.text().collect::<String>())))
            .collect();

        if values.len() >= 6 {
            rows.push(StatLevelRow {
                level,
                hp_before: values[0],
                hp_after: values[1],
                atk_before: values[2],
                atk_after: values[3],
                def_before: values[4],
                def_after: values[5],
            });
        } else if values.len() == 3 {
            rows.push(StatLevelRow {
                level,
                hp_before: values[0],
                hp_after: values[0],
                atk_before: values[1],
                atk_after: values[1],
                def_before: values[2],
                def_after: values[2],
            });
        }
    }
    rows
}

fn parse_character_stats_footer(table: scraper::ElementRef<'_>) -> (Option<f64>, Option<f64>) {
    let tr_sel = Selector::parse("tr").unwrap();
    let th_sel = Selector::parse("th").unwrap();
    let td_sel = Selector::parse("td").unwrap();
    let mut speed = None;
    let mut max_energy = None;
    for row in table.select(&tr_sel) {
        if let Some(th) = row.select(&th_sel).next() {
            let label = clean_text(&th.text().collect::<String>());
            let val = row
                .select(&td_sel)
                .next()
                .map(|td| clean_text(&td.text().collect::<String>()));
            if label.contains("速度") {
                speed = val.and_then(|s| parse_number(&s));
            } else if label.contains("能量") {
                max_energy = val.and_then(|s| parse_number(&s));
            }
        }
    }
    (speed, max_energy)
}

fn parse_ascension_materials(doc: &Html) -> Vec<AscensionTier> {
    let Some(section) = section_elements_by_heading(doc, "角色晋阶材料") else {
        return Vec::new();
    };
    let Some(table) = first_wikitable_in_section(&section) else {
        return Vec::new();
    };

    let tr_sel = Selector::parse("tr").unwrap();
    let th_sel = Selector::parse("th").unwrap();
    let td_sel = Selector::parse("td").unwrap();
    let mut tiers = Vec::new();
    let mut current_tier_labels: Vec<String> = Vec::new();

    for row in table.select(&tr_sel) {
        let ths: Vec<_> = row.select(&th_sel).collect();
        let tds: Vec<_> = row.select(&td_sel).collect();

        if ths.len() >= 2 && tds.is_empty() {
            current_tier_labels = ths
                .iter()
                .map(|th| clean_text(&th.text().collect::<String>()))
                .collect();
        } else if !tds.is_empty() && !current_tier_labels.is_empty() {
            for (i, td) in tds.iter().enumerate() {
                let label = current_tier_labels.get(i).cloned().unwrap_or_default();
                if label.contains("总计") {
                    continue;
                }
                let materials = parse_material_cell(*td);
                if !materials.is_empty() {
                    tiers.push(AscensionTier {
                        tiers: vec![label],
                        materials,
                    });
                }
            }
        }
    }
    tiers
}

fn parse_eidolons(doc: &Html, title: &str) -> Result<Vec<Eidolon>> {
    let section = section_elements_by_heading(doc, "星魂").ok_or_else(|| {
        ScraperError::parse(title, "找不到星魂区块")
    })?;
    let table = first_wikitable_in_section(&section).ok_or_else(|| {
        ScraperError::parse(title, "星魂区块无 wikitable")
    })?;

    let rows = parse_wikitable(table)?;
    let mut eidolons = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let name = row
            .get("名称")
            .or_else(|| row.get("col_0"))
            .cloned()
            .unwrap_or_default();
        let effect = row
            .get("效果")
            .or_else(|| row.get("col_1"))
            .cloned()
            .unwrap_or_default();
        if !name.is_empty() {
            eidolons.push(Eidolon {
                index: (i + 1) as u8,
                name,
                effect,
            });
        }
    }
    Ok(eidolons)
}

fn parse_skills(doc: &Html) -> Vec<Skill> {
    let Some(section) = section_elements_by_heading(doc, "行迹") else {
        return Vec::new();
    };

    let mut skills = Vec::new();
    let section_html: String = section
        .iter()
        .map(|el| el.html())
        .collect::<Vec<_>>()
        .join("");
    let section_doc = parse_html(&section_html);

    // 技能块通常以「普攻 - 名称」「战技 - 名称」等标题区分
    let table_sel = Selector::parse("table.wikitable").unwrap();

    // 遍历行迹区内所有 wikitable，结合前文标题推断技能类型
    let all_text = section_doc.root_element().text().collect::<String>();
    let kind_markers = [
        ("普攻", "basic"),
        ("战技", "skill"),
        ("终结技", "ult"),
        ("秘技", "technique"),
        ("天赋", "talent"),
    ];

    for table in section_doc.select(&table_sel) {
        // 找表格前的标题文本
        let prev_text = table
            .prev_siblings()
            .filter_map(|n| {
                if let scraper::Node::Text(t) = n.value() {
                    Some(t.to_string())
                } else {
                    None
                }
            })
            .collect::<String>();

        let context = format!("{prev_text} {all_text}");
        let kind = kind_markers
            .iter()
            .find(|(marker, _)| context.contains(marker))
            .map(|(_, k)| k.to_string())
            .unwrap_or_else(|| "unknown".to_string());

        let scaling_rows = parse_wikitable(table).unwrap_or_default();
        if scaling_rows.is_empty() {
            continue;
        }

        skills.push(Skill {
            kind: kind.clone(),
            name: extract_skill_name(&context, &kind),
            skill_type: None,
            description: None,
            tags: Vec::new(),
            scaling_tables: vec![ScalingTable {
                headers: scaling_rows
                    .first()
                    .map(|r| r.keys().cloned().collect())
                    .unwrap_or_default(),
                rows: scaling_rows,
            }],
        });
    }

    // 若上面策略未抓到，至少从 section 全文提取带「 - 」的技能名
    if skills.is_empty() {
        for (marker, kind) in kind_markers {
            if let Some(name) = extract_skill_name_after_marker(&section_html, marker) {
                skills.push(Skill {
                    kind: kind.to_string(),
                    name,
                    skill_type: None,
                    description: None,
                    tags: Vec::new(),
                    scaling_tables: Vec::new(),
                });
            }
        }
    }

    skills
}

fn extract_skill_name(context: &str, kind: &str) -> String {
    let marker = match kind {
        "basic" => "普攻",
        "skill" => "战技",
        "ult" => "终结技",
        "technique" => "秘技",
        "talent" => "天赋",
        _ => return String::new(),
    };
    extract_skill_name_after_marker(context, marker).unwrap_or_default()
}

fn extract_skill_name_after_marker(text: &str, marker: &str) -> Option<String> {
    if let Some(pos) = text.find(marker) {
        let slice = &text[pos..];
        if let Some(dash) = slice.find(" - ") {
            let after = &slice[dash + 3..];
            let name: String = after
                .chars()
                .take_while(|c| *c != '\n' && *c != '<')
                .collect();
            let cleaned = clean_text(&name);
            if !cleaned.is_empty() {
                return Some(cleaned);
            }
        }
    }
    None
}

fn parse_traces(doc: &Html) -> Vec<TraceNode> {
    let Some(section) = section_elements_by_heading(doc, "行迹") else {
        return Vec::new();
    };
    let mut nodes = Vec::new();
    let section_text: String = section
        .iter()
        .map(|el| el.text().collect::<String>())
        .collect();

    // 额外能力块：「效果加成[额外能力N]」
    for part in section_text.split("效果加成") {
        if part.contains("额外能力") {
            if let Some(name_start) = part.rfind('\n') {
                let name = clean_text(&part[name_start..]);
                if !name.is_empty() && name.chars().count() < 50 {
                    nodes.push(TraceNode {
                        name,
                        description: None,
                        stat_bonus: None,
                    });
                }
            }
        }
    }
    nodes
}

fn parse_stories(doc: &Html) -> Vec<StoryEntry> {
    let Some(section) = section_elements_by_heading(doc, "角色故事") else {
        return Vec::new();
    };
    let mut stories = Vec::new();
    for el in &section {
        let text = clean_text(&el.text().collect::<String>());
        if text.contains("角色故事") && text.len() > 20 {
            if let Some(idx) = text.find('•') {
                let title = clean_text(&text[..idx]);
                let content = clean_text(&text[idx..]);
                if content.len() > 50 {
                    stories.push(StoryEntry { title, content });
                }
            }
        }
    }

    // 备选：从折叠框 table 提取
    if stories.is_empty() {
        let table_sel = Selector::parse("table").unwrap();
        for el in section {
            for row in el.select(&table_sel) {
                let cells: Vec<_> = select_all(row, "td");
                for cell in cells {
                    let t = clean_text(&cell.text().collect::<String>());
                    if t.contains("角色故事") && t.len() > 100 {
                        stories.push(StoryEntry {
                            title: t.chars().take(20).collect(),
                            content: t,
                        });
                    }
                }
            }
        }
    }
    stories
}

fn parse_extras(doc: &Html) -> HashMap<String, String> {
    let section = section_elements_by_heading(doc, "其它信息");
    section
        .as_ref()
        .and_then(|s| first_wikitable_in_section(s))
        .map(parse_kv_wikitable)
        .unwrap_or_default()
}

/// 调试用：返回页面所有 h2 标题。
pub fn debug_headings(html: &str) -> Vec<String> {
    list_h2_headings(&parse_html(html))
}
