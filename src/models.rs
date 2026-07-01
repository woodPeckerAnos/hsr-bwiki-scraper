//! 输出 JSON 的数据模型。
//!
//! 所有 struct 均通过 `serde` 序列化，字段名与 `data-schema.md` 文档一致。
//! 这些模型描述的是 **Wiki 原生结构**，与 `simulator/data/` 的 schema 不同。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 所有实体共用的元数据。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityMeta {
    /// 中文显示名
    pub name: String,
    /// 英文名（若有）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_en: Option<String>,
    /// URL 安全的 slug，用于文件名
    pub slug: String,
    /// MediaWiki 页面标题
    pub wiki_title: String,
    /// 完整 Wiki URL
    pub wiki_url: String,
    /// MediaWiki pageid
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_id: Option<u64>,
    /// 页面 revision id，用于增量抓取
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rev_id: Option<u64>,
    /// 抓取时间（UTC）
    pub scraped_at: DateTime<Utc>,
    /// 数据来源标识
    pub source: String,
}

/// 角色详情 JSON 根结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterDetail {
    pub meta: EntityMeta,
    pub profile: HashMap<String, String>,
    pub base_stats: CharacterBaseStats,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ascension_materials: Vec<AscensionTier>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub eidolons: Vec<Eidolon>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<Skill>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub traces: Vec<TraceNode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stories: Vec<StoryEntry>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub extras: HashMap<String, String>,
}

/// 角色等级成长属性。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterBaseStats {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub level_rows: Vec<StatLevelRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_energy: Option<f64>,
}

/// 单等级属性行（含突破前/后）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatLevelRow {
    pub level: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp_before: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp_after: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atk_before: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atk_after: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub def_before: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub def_after: Option<f64>,
}

/// 晋阶材料（按等级段分组）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AscensionTier {
    pub tiers: Vec<String>,
    pub materials: Vec<MaterialItem>,
}

/// 材料项（名称 + 数量）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialItem {
    pub name: String,
    pub count: u32,
}

/// 星魂条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Eidolon {
    pub index: u8,
    pub name: String,
    pub effect: String,
}

/// 技能条目（普攻/战技/终结技/秘技/天赋及其变体）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub kind: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scaling_tables: Vec<ScalingTable>,
}

/// 技能等级倍率表。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScalingTable {
    pub headers: Vec<String>,
    pub rows: Vec<HashMap<String, String>>,
}

/// 行迹节点。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceNode {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stat_bonus: Option<String>,
}

/// 角色故事。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryEntry {
    pub title: String,
    pub content: String,
}

/// 光锥详情 JSON 根结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightConeDetail {
    pub meta: EntityMeta,
    pub profile: HashMap<String, String>,
    pub base_stats: LightConeBaseStats,
    pub passive: LightConePassive,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ascension_materials: Vec<AscensionTier>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_characters: Vec<String>,
}

/// 光锥等级属性。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightConeBaseStats {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub level_rows: Vec<HashMap<String, String>>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub summary: HashMap<String, String>,
}

/// 光锥被动技能。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightConePassive {
    pub name: String,
    pub description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub superimposition_levels: Vec<String>,
}

/// 遗器套装详情 JSON 根结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelicSetDetail {
    pub meta: EntityMeta,
    pub profile: HashMap<String, String>,
    pub effects: RelicEffects,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lore: Vec<LoreEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_characters: Vec<String>,
}

/// 遗器二件套/四件套效果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelicEffects {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_piece: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub four_piece: Option<String>,
}

/// 遗器来历（按部位/tab 分组）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoreEntry {
    pub title: String,
    pub content: String,
}

/// catalog.json 索引条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub slug: String,
    pub name: String,
    pub wiki_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rev_id: Option<u64>,
}

/// catalog.json 根结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub scraped_at: DateTime<Utc>,
    pub source: String,
    pub characters: Vec<CatalogEntry>,
    pub light_cones: Vec<CatalogEntry>,
    pub relic_sets: Vec<CatalogEntry>,
}

/// 实体类型枚举，用于 CLI 与 crawl 调度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityKind {
    Character,
    LightCone,
    RelicSet,
}

impl EntityKind {
    pub fn category_name(self) -> &'static str {
        match self {
            Self::Character => "角色",
            Self::LightCone => "光锥",
            Self::RelicSet => "遗器",
        }
    }

    pub fn output_subdir(self) -> &'static str {
        match self {
            Self::Character => "characters",
            Self::LightCone => "light_cones",
            Self::RelicSet => "relic_sets",
        }
    }
}
