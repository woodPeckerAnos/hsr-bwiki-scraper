//! MediaWiki API 客户端。
//!
//! 封装 BWIKI 的 `parse` 与 `categorymembers` 端点，
//! 详见 `docs/mediawiki-api.md`。

use crate::error::{Result, ScraperError};
use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;
use tokio::time::sleep;

/// BWIKI 基础 URL。
pub const WIKI_BASE: &str = "https://wiki.biligame.com/sr";
pub const API_URL: &str = "https://wiki.biligame.com/sr/api.php";
pub const USER_AGENT: &str = "star-rail-compute-on/bwiki-scraper";

/// 两次请求之间的最小间隔（礼貌爬取）。
pub const REQUEST_INTERVAL: Duration = Duration::from_secs(1);

/// Parse API 返回的页面内容。
#[derive(Debug, Clone)]
pub struct ParsedPage {
    pub title: String,
    pub page_id: Option<u64>,
    pub rev_id: Option<u64>,
    pub html: String,
}

/// Category 成员条目。
#[derive(Debug, Clone, Deserialize)]
pub struct CategoryMember {
    pub pageid: u64,
    pub title: String,
}

#[derive(Debug, Deserialize)]
struct ApiResponse<T> {
    #[serde(default)]
    error: Option<ApiErrorBody>,
    #[serde(flatten)]
    body: T,
}

#[derive(Debug, Deserialize)]
struct ApiErrorBody {
    code: String,
    info: String,
}

#[derive(Debug, Deserialize)]
struct ParseResponse {
    parse: Option<ParseBody>,
}

#[derive(Debug, Deserialize)]
struct ParseBody {
    title: String,
    pageid: Option<u64>,
    revid: Option<u64>,
    text: Option<ParseText>,
}

#[derive(Debug, Deserialize)]
struct ParseText {
    #[serde(rename = "*")]
    html: String,
}

#[derive(Debug, Deserialize)]
struct CategoryResponse {
    #[serde(default)]
    batchcomplete: Option<String>,
    #[serde(default)]
    r#continue: Option<CategoryContinue>,
    query: Option<CategoryQuery>,
}

#[derive(Debug, Deserialize)]
struct CategoryContinue {
    cmcontinue: String,
}

#[derive(Debug, Deserialize)]
struct CategoryQuery {
    categorymembers: Vec<CategoryMember>,
}

/// 带限速的 MediaWiki API 客户端。
#[derive(Debug, Clone)]
pub struct WikiClient {
    http: Client,
}

impl WikiClient {
    /// 创建新的 API 客户端，配置 User-Agent 与超时。
    pub fn new() -> Result<Self> {
        let http = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(60))
            .build()?;
        Ok(Self { http })
    }

    /// 获取页面渲染 HTML（`action=parse`）。
    pub async fn parse_page(&self, title: &str) -> Result<ParsedPage> {
        self.throttle().await;

        let url = format!(
            "{API_URL}?action=parse&page={}&format=json&prop=text|revid",
            urlencoding::encode(title)
        );

        let resp: ApiResponse<ParseResponse> = self.fetch_json(&url).await?;
        let parse = resp
            .body
            .parse
            .ok_or_else(|| ScraperError::parse(title, "parse 响应缺少 parse 字段"))?;

        let html = parse
            .text
            .map(|t| t.html)
            .ok_or_else(|| ScraperError::parse(title, "parse 响应缺少 HTML 文本"))?;

        Ok(ParsedPage {
            title: parse.title,
            page_id: parse.pageid,
            rev_id: parse.revid,
            html,
        })
    }

    /// 列出 Category 下所有成员，自动处理分页。
    pub async fn list_category(&self, category: &str) -> Result<Vec<CategoryMember>> {
        let mut members = Vec::new();
        let mut continue_token: Option<String> = None;

        loop {
            self.throttle().await;

            let mut url = format!(
                "{API_URL}?action=query&list=categorymembers&cmtitle=Category:{}&cmlimit=500&format=json",
                urlencoding::encode(category)
            );
            if let Some(token) = &continue_token {
                url.push_str("&cmcontinue=");
                url.push_str(&urlencoding::encode(token));
            }

            let resp: ApiResponse<CategoryResponse> = self.fetch_json(&url).await?;
            if let Some(query) = resp.body.query {
                members.extend(query.categorymembers);
            }

            if resp.body.batchcomplete.is_some() {
                break;
            }
            continue_token = resp.body.r#continue.map(|c| c.cmcontinue);
            if continue_token.is_none() {
                break;
            }
        }

        Ok(members)
    }

    async fn fetch_json<T: serde::de::DeserializeOwned>(&self, url: &str) -> Result<ApiResponse<T>> {
        let mut last_err = None;
        for attempt in 0..3 {
            if attempt > 0 {
                // 指数退避：2s, 4s
                sleep(Duration::from_secs(2u64.pow(attempt))).await;
            }
            match self.http.get(url).send().await {
                Ok(response) => {
                    if !response.status().is_success() {
                        last_err = Some(ScraperError::Api(format!(
                            "HTTP {} for {}",
                            response.status(),
                            url
                        )));
                        continue;
                    }
                    let parsed: ApiResponse<T> = response.json().await?;
                    if let Some(err) = parsed.error {
                        return Err(ScraperError::Api(format!("{}: {}", err.code, err.info)));
                    }
                    return Ok(parsed);
                }
                Err(e) => last_err = Some(ScraperError::Http(e)),
            }
        }
        Err(last_err.unwrap_or_else(|| ScraperError::Api("未知请求错误".into())))
    }

    async fn throttle(&self) {
        sleep(REQUEST_INTERVAL).await;
    }
}

impl Default for WikiClient {
    fn default() -> Self {
        Self::new().expect("创建 WikiClient 失败")
    }
}

/// 根据 wiki 标题生成 URL 安全的 slug（保留中文，替换非法文件名字符）。
pub fn title_to_slug(title: &str) -> String {
    title
        .replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_")
        .trim()
        .to_string()
}

/// 构造实体的 Wiki 页面 URL。
pub fn wiki_page_url(title: &str) -> String {
    format!("{WIKI_BASE}/{}", urlencoding::encode(title))
}
