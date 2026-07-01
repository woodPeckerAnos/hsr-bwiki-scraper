//! HTML 解析公共工具。
//!
//! 提供 wikitable 解析、h2 区块切分、文本清洗等函数，
//! 供 `parsers/` 下各实体解析器复用。

use crate::error::{Result, ScraperError};
use scraper::{ElementRef, Html, Selector};
use std::collections::HashMap;

/// 解析 HTML 字符串为 `scraper::Html` 文档。
pub fn parse_html(html: &str) -> Html {
    Html::parse_document(html)
}

/// 清洗单元格/段落文本：去空白、解码常见 HTML 实体。
pub fn clean_text(raw: &str) -> String {
    raw.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace('\n', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string()
}

/// 尝试将百分比字符串转为小数（"25%" → 0.25）。
pub fn parse_percent(s: &str) -> Option<f64> {
    let trimmed = s.trim().trim_end_matches('%');
    trimmed.parse::<f64>().ok().map(|v| v / 100.0)
}

/// 尝试解析浮点数，忽略 "-" 占位符。
pub fn parse_number(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() || t == "-" {
        return None;
    }
    t.replace(',', "").parse().ok()
}

/// 查找第一个匹配 selector 的元素。
pub fn select_first<'a>(parent: ElementRef<'a>, selector: &str) -> Option<ElementRef<'a>> {
    let sel = Selector::parse(selector).ok()?;
    parent.select(&sel).next()
}

/// 收集所有匹配 selector 的元素。
pub fn select_all<'a>(parent: ElementRef<'a>, selector: &str) -> Vec<ElementRef<'a>> {
    Selector::parse(selector)
        .ok()
        .map(|sel| parent.select(&sel).collect())
        .unwrap_or_default()
}

/// 按 h2 标题（`span.mw-headline` 文本）定位章节，返回该 h2 到下一个 h2 之间的元素序列。
pub fn section_elements_by_heading<'a>(
    doc: &'a Html,
    heading: &str,
) -> Option<Vec<ElementRef<'a>>> {
    collect_section_after_h2(doc, heading)
}

fn heading_matches(h2: ElementRef<'_>, heading: &str) -> bool {
    select_first(h2, "span.mw-headline")
        .map(|s| clean_text(s.text().collect::<String>().as_str()) == heading)
        .unwrap_or(false)
}

/// 收集指定 h2 标题之后、下一个 h2 之前的所有同级/后续节点内容。
fn collect_section_after_h2<'a>(doc: &'a Html, heading: &str) -> Option<Vec<ElementRef<'a>>> {
    let h2_sel = Selector::parse("h2").ok()?;
    let all_h2: Vec<_> = doc.select(&h2_sel).collect();
    let idx = all_h2
        .iter()
        .position(|h2| heading_matches(*h2, heading))?;

    let start = all_h2[idx].id();
    let end = all_h2.get(idx + 1).map(|h| h.id());

    // 收集 start 与 end 之间的 wikitable 和其他元素
    let mut in_section = false;
    let mut result = Vec::new();
    let any_sel = Selector::parse("h2, table.wikitable, div.resp-tabs").ok()?;

    for el in doc.select(&any_sel) {
        if el.id() == start {
            in_section = true;
            continue;
        }
        if let Some(end_id) = end {
            if el.id() == end_id {
                break;
            }
        }
        if in_section {
            result.push(el);
        }
    }
    Some(result)
}

/// 在章节元素列表中取第一个 wikitable。
pub fn first_wikitable_in_section<'a>(section: &'a [ElementRef<'a>]) -> Option<ElementRef<'a>> {
    let table_sel = Selector::parse("table.wikitable").ok()?;
    for el in section {
        if el.value().name() == "table" && el.value().attr("class").unwrap_or("").contains("wikitable") {
            return Some(*el);
        }
        if let Some(t) = el.select(&table_sel).next() {
            return Some(t);
        }
    }
    None
}

/// 将 wikitable 解析为行列表（每行是 列名→值 的 HashMap）。
///
/// 表头取自第一行 `<th>`；若首行有 rowspan/colspan 导致多行表头，则合并文本。
/// 数据行取自 `<tbody> tr` 中含 `<td>` 的行。
pub fn parse_wikitable(table: ElementRef<'_>) -> Result<Vec<HashMap<String, String>>> {
    let tr_sel = Selector::parse("tr").map_err(|e| {
        ScraperError::parse("wikitable", format!("selector 错误: {e}"))
    })?;
    let th_sel = Selector::parse("th").map_err(|e| {
        ScraperError::parse("wikitable", format!("selector 错误: {e}"))
    })?;
    let td_sel = Selector::parse("td").map_err(|e| {
        ScraperError::parse("wikitable", format!("selector 错误: {e}"))
    })?;

    let rows: Vec<_> = table.select(&tr_sel).collect();
    if rows.is_empty() {
        return Ok(Vec::new());
    }

    // 收集表头：合并前几行 th
    let mut headers: Vec<String> = Vec::new();
    let mut data_start = 0usize;

    for (i, row) in rows.iter().enumerate() {
        let ths: Vec<_> = row.select(&th_sel).collect();
        let tds: Vec<_> = row.select(&td_sel).collect();
        if !ths.is_empty() && tds.is_empty() {
            let row_headers: Vec<String> = ths
                .iter()
                .map(|th| clean_text(&th.text().collect::<String>()))
                .filter(|h| !h.is_empty())
                .collect();
            if headers.is_empty() {
                headers = row_headers;
            } else if row_headers.len() > headers.len() {
                // 子表头行（如「突破前/突破后」）
                headers = expand_subheaders(&headers, &row_headers);
            }
            data_start = i + 1;
        } else if !tds.is_empty() {
            break;
        }
    }

    if headers.is_empty() {
        // 键值对形式：每行 th + td
        let mut kv_rows = Vec::new();
        for row in &rows {
            let ths: Vec<_> = row.select(&th_sel).collect();
            let tds: Vec<_> = row.select(&td_sel).collect();
            if ths.len() == 1 && !tds.is_empty() {
                let key = clean_text(&ths[0].text().collect::<String>());
                let val = clean_text(&tds.iter().map(|td| td.text().collect::<String>()).collect::<Vec<_>>().join(" "));
                if !key.is_empty() {
                    let mut map = HashMap::new();
                    map.insert(key, val);
                    kv_rows.push(map);
                }
            }
        }
        return Ok(kv_rows);
    }

    let mut result = Vec::new();
    for row in rows.iter().skip(data_start) {
        let tds: Vec<_> = row.select(&td_sel).collect();
        if tds.is_empty() {
            continue;
        }
        let mut map = HashMap::new();
        for (i, td) in tds.iter().enumerate() {
            let key = headers
                .get(i)
                .cloned()
                .unwrap_or_else(|| format!("col_{i}"));
            let val = clean_text(&td.text().collect::<String>());
            map.insert(key, val);
        }
        // 首列可能是 level（th 而非 td）
        let ths: Vec<_> = row.select(&th_sel).collect();
        if let Some(first_th) = ths.first() {
            let level = clean_text(&first_th.text().collect::<String>());
            if !level.is_empty() {
                map.insert("等级".to_string(), level);
            }
        }
        if !map.values().all(|v| v.is_empty()) {
            result.push(map);
        }
    }
    Ok(result)
}

/// 合并双层表头（如「生命值」+「突破前/突破后」→「生命值_突破前」）。
fn expand_subheaders(parent: &[String], child: &[String]) -> Vec<String> {
    if parent.len() == 1 && child.len() > 1 {
        return child
            .iter()
            .map(|c| format!("{}_{}", parent[0], c))
            .collect();
    }
    if parent.len() == 3 && child.len() == 6 {
        // 典型角色属性表：HP/ATK/DEF × before/after
        let mut out = Vec::new();
        let subs = ["突破前", "突破后"];
        for p in parent {
            for s in subs {
                out.push(format!("{p}_{s}"));
            }
        }
        return out;
    }
    child.to_vec()
}

/// 解析 th/td 键值对表格（profile 类 wikitable）。
pub fn parse_kv_wikitable(table: ElementRef<'_>) -> HashMap<String, String> {
    let tr_sel = Selector::parse("tr").unwrap();
    let th_sel = Selector::parse("th").unwrap();
    let td_sel = Selector::parse("td").unwrap();
    let mut map = HashMap::new();

    for row in table.select(&tr_sel) {
        let ths: Vec<_> = row.select(&th_sel).collect();
        let tds: Vec<_> = row.select(&td_sel).collect();
        if ths.is_empty() || tds.is_empty() {
            continue;
        }
        // 两列键值对：th, td, th, td
        if ths.len() == tds.len() {
            for (th, td) in ths.iter().zip(tds.iter()) {
                let key = clean_text(&th.text().collect::<String>());
                let val = clean_text(&td.text().collect::<String>());
                if !key.is_empty() {
                    map.insert(key, val);
                }
            }
        } else if ths.len() == 1 {
            let key = clean_text(&ths[0].text().collect::<String>());
            let val = clean_text(
                &tds
                    .iter()
                    .map(|td| td.text().collect::<String>())
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            if !key.is_empty() {
                map.insert(key, val);
            }
        }
    }
    map
}

/// 从 sr-iconLarge 材料块提取 MaterialItem 列表。
pub fn parse_material_cell(cell: ElementRef<'_>) -> Vec<crate::models::MaterialItem> {
    let item_sel = Selector::parse("div.sr-iconLarge.item.cailiao").unwrap();
    let mut items = Vec::new();
    for item in cell.select(&item_sel) {
        let count = select_first(item, "div.sr-iconLTop")
            .map(|e| clean_text(&e.text().collect::<String>()))
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let name = select_first(item, "a")
            .and_then(|a| a.value().attr("title").map(String::from))
            .or_else(|| {
                select_first(item, "font").map(|f| clean_text(&f.text().collect::<String>()))
            })
            .unwrap_or_default();
        if !name.is_empty() {
            items.push(crate::models::MaterialItem { name, count });
        }
    }
    items
}

/// 提取页面中所有指向角色的链接文本（推荐角色区块）。
pub fn extract_character_link_titles(container: ElementRef<'_>) -> Vec<String> {
    let a_sel = Selector::parse("a[title]").unwrap();
    let mut names = Vec::new();
    for a in container.select(&a_sel) {
        if let Some(title) = a.value().attr("title") {
            let t = title.trim();
            // 过滤材料、成就等非角色链接
            if !t.is_empty()
                && !t.contains("编辑")
                && !t.contains("文件:")
                && !t.contains("模板:")
                && !t.starts_with("历史")
            {
                let cleaned = clean_text(t);
                if !cleaned.is_empty() && !names.contains(&cleaned) {
                    names.push(cleaned);
                }
            }
        }
    }
    names
}

/// 从稀有度 img alt 推断星数（"5星.png" → 5）。
pub fn rarity_from_cell(text: &str) -> Option<u8> {
    if text.contains('5') || text.contains("5星") {
        Some(5)
    } else if text.contains('4') || text.contains("4星") {
        Some(4)
    } else if text.contains('3') || text.contains("3星") {
        Some(3)
    } else {
        None
    }
}

/// 获取文档中指定 id 的 wikitable（如 `#属性`）。
pub fn table_by_id<'a>(doc: &'a Html, id: &str) -> Option<ElementRef<'a>> {
    let sel = Selector::parse(&format!("table#{id}")).ok()?;
    doc.select(&sel).next()
}

/// 列出文档中所有 h2 标题文本（调试用）。
pub fn list_h2_headings(doc: &Html) -> Vec<String> {
    let h2_sel = Selector::parse("h2").unwrap();
    doc.select(&h2_sel)
        .filter_map(|h2| {
            select_first(h2, "span.mw-headline")
                .map(|s| clean_text(&s.text().collect::<String>()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_text_strips_whitespace() {
        assert_eq!(clean_text("  hello   world  "), "hello world");
    }

    #[test]
    fn parse_percent_works() {
        assert_eq!(parse_percent("25%"), Some(0.25));
    }

    #[test]
    fn title_to_slug_via_client() {
        assert_eq!(
            crate::client::title_to_slug("千冶•刃"),
            "千冶•刃"
        );
    }
}
