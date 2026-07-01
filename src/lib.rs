//! # bwiki-scraper
//!
//! 崩坏：星穹铁道 BWIKI 爬虫库。
//!
//! 从 [BWIKI](https://wiki.biligame.com/sr/) 抓取角色、光锥、遗器套装详情，
//! 解析为 Wiki 原生 JSON。详见项目 `README.md` 与 `docs/` 目录。

pub mod client;
pub mod crawl;
pub mod error;
pub mod models;
pub mod parsers;
pub mod utils;

pub use client::WikiClient;
pub use crawl::{crawl_all, crawl_kind, crawl_one, CrawlOptions};
pub use error::{Result, ScraperError};
pub use models::EntityKind;
