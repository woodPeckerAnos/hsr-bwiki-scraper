//! 实体解析器模块。
//!
//! - [`character`] — 角色详情
//! - [`light_cone`] — 光锥详情
//! - [`relic_set`] — 遗器套装详情

pub mod base;
pub mod character;
pub mod light_cone;
pub mod relic_set;

use crate::client::ParsedPage;
use crate::error::Result;
use crate::models::{CharacterDetail, EntityKind, LightConeDetail, RelicSetDetail};

/// 根据实体类型 dispatch 到对应解析器。
pub fn parse_by_kind(kind: EntityKind, page: ParsedPage) -> Result<ParsedEntity> {
    match kind {
        EntityKind::Character => Ok(ParsedEntity::Character(
            character::parse_character(page)?,
        )),
        EntityKind::LightCone => Ok(ParsedEntity::LightCone(
            light_cone::parse_light_cone(page)?,
        )),
        EntityKind::RelicSet => Ok(ParsedEntity::RelicSet(relic_set::parse_relic_set(page)?)),
    }
}

/// 解析结果的枚举包装，便于 crawl 层统一写入。
#[derive(Debug)]
pub enum ParsedEntity {
    Character(CharacterDetail),
    LightCone(LightConeDetail),
    RelicSet(RelicSetDetail),
}

impl ParsedEntity {
    pub fn slug(&self) -> &str {
        match self {
            Self::Character(c) => &c.meta.slug,
            Self::LightCone(l) => &l.meta.slug,
            Self::RelicSet(r) => &r.meta.slug,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Character(c) => &c.meta.name,
            Self::LightCone(l) => &l.meta.name,
            Self::RelicSet(r) => &r.meta.name,
        }
    }

    pub fn rev_id(&self) -> Option<u64> {
        match self {
            Self::Character(c) => c.meta.rev_id,
            Self::LightCone(l) => l.meta.rev_id,
            Self::RelicSet(r) => r.meta.rev_id,
        }
    }

    pub fn wiki_title(&self) -> &str {
        match self {
            Self::Character(c) => &c.meta.wiki_title,
            Self::LightCone(l) => &l.meta.wiki_title,
            Self::RelicSet(r) => &r.meta.wiki_title,
        }
    }
}
