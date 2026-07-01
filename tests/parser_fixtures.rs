//! 角色解析器集成测试（使用本地 HTML fixture，不连外网）。

use bwiki_scraper::crawl::parse_fixture_html;
use bwiki_scraper::EntityKind;
use std::fs;
use std::path::PathBuf;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn load_fixture(name: &str) -> (String, u64, u64) {
    let html = fs::read_to_string(fixture_path(&format!("{name}.html"))).unwrap();
    let meta: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(fixture_path(&format!("{name}.meta.json"))).unwrap())
            .unwrap();
    let page_id = meta["pageid"].as_u64().unwrap_or(0);
    let rev_id = meta["revid"].as_u64().unwrap_or(0);
    (html, page_id, rev_id)
}

#[test]
fn parse_character_qianye_ren() {
    let (html, page_id, rev_id) = load_fixture("character_qianye_ren");
    let parsed = parse_fixture_html(
        EntityKind::Character,
        "千冶•刃",
        &html,
        Some(page_id),
        Some(rev_id),
    )
    .unwrap();

    let bwiki_scraper::parsers::ParsedEntity::Character(character) = parsed else {
        panic!("expected character");
    };

    assert_eq!(character.meta.name, "千冶•刃");
    assert_eq!(character.eidolons.len(), 6, "应有 6 个星魂");
    assert!(!character.skills.is_empty(), "skills 不应为空");
    assert!(
        !character.base_stats.level_rows.is_empty(),
        "等级属性表不应为空"
    );
    let lvl80 = character
        .base_stats
        .level_rows
        .iter()
        .find(|r| r.level == 80);
    assert!(lvl80.is_some(), "应包含 80 级属性");
    assert_eq!(character.base_stats.speed, Some(107.0));
    assert_eq!(character.base_stats.max_energy, Some(160.0));
}

#[test]
fn parse_light_cone_if_time_is_a_flower() {
    let (html, page_id, rev_id) = load_fixture("light_cone_if_time_is_a_flower");
    let parsed = parse_fixture_html(
        EntityKind::LightCone,
        "如果时间是一朵花",
        &html,
        Some(page_id),
        Some(rev_id),
    )
    .unwrap();

    let bwiki_scraper::parsers::ParsedEntity::LightCone(lc) = parsed else {
        panic!("expected light cone");
    };

    assert_eq!(lc.meta.name, "如果时间是一朵花");
    assert!(!lc.passive.description.is_empty(), "passive 描述不应为空");
    assert_eq!(lc.passive.name, "希冀");
    assert!(
        !lc.base_stats.level_rows.is_empty(),
        "详细属性表不应为空"
    );
}

#[test]
fn parse_relic_set_thousand_stars() {
    let (html, page_id, rev_id) = load_fixture("relic_set_thousand_stars");
    let parsed = parse_fixture_html(
        EntityKind::RelicSet,
        "千星荟萃之城",
        &html,
        Some(page_id),
        Some(rev_id),
    )
    .unwrap();

    let bwiki_scraper::parsers::ParsedEntity::RelicSet(relic) = parsed else {
        panic!("expected relic set");
    };

    assert_eq!(relic.meta.name, "千星荟萃之城");
    let two_pc = relic.effects.two_piece.as_deref().unwrap_or("");
    assert!(
        two_pc.contains("追加攻击"),
        "二件套效果应含「追加攻击」，实际: {two_pc}"
    );
    assert!(!relic.lore.is_empty(), "遗器来历不应为空");
}
