# 架构说明

## 整体数据流

```
Category API          Parse API
(发现条目)            (获取 HTML)
     │                     │
     └──────────┬──────────┘
                ▼
          WikiClient
         (限速 1 req/s)
                │
                ▼
         parsers/*
    character / light_cone / relic_set
                │
                ▼
           data/*.json
                │
                ▼
          catalog.json
```

## 模块职责

| 模块 | 文件 | 职责 |
|------|------|------|
| `client` | `src/client.rs` | MediaWiki API 封装：parse、categorymembers |
| `crawl` | `src/crawl.rs` | 调度：发现 → 抓取 → 解析 → 写入 → catalog |
| `models` | `src/models.rs` | 输出 JSON 的 struct 定义 |
| `error` | `src/error.rs` | `ScraperError` 错误类型 |
| `utils` | `src/utils.rs` | wikitable 解析、h2 区块切分、文本清洗 |
| `parsers` | `src/parsers/` | 三类实体 HTML → JSON 解析器 |
| `main` | `src/main.rs` | clap CLI 入口 |

## 解析器子模块

| 解析器 | 文件 | 对应 Wiki 页面 |
|--------|------|----------------|
| character | `parsers/character.rs` | 角色详情（如千冶•刃） |
| light_cone | `parsers/light_cone.rs` | 光锥详情 |
| relic_set | `parsers/relic_set.rs` | 遗器套装详情 |

每个解析器按 **h2 标题**（`span.mw-headline`）切分页面区块，再从 `table.wikitable` 提取结构化数据。

## 错误传播

```
parsers/*  →  Result<T, ScraperError>     (库层，thiserror)
crawl/*    →  Result<T, ScraperError>
main.rs    →  anyhow::Result              (CLI 层，.context() 附加标题)
```

## 增量抓取（--resume）

1. 读取已存在 JSON 的 `meta.rev_id`
2. 请求 Parse API 获取当前 `revid`
3. 若相同则跳过，否则重新解析并覆盖

## 列表发现策略

**主路径**：MediaWiki Category API

- `Category:角色` → ~87 个角色
- `Category:光锥` → ~162 个光锥
- `Category:遗器` → ~58 套遗器

自动处理 `cmcontinue` 分页。

**不依赖** CardSelectTr.js 动态筛选（需浏览器执行 JS）。

## 礼貌爬取

- User-Agent: `star-rail-compute-on/bwiki-scraper`
- 请求间隔 ≥ 1 秒
- 失败最多重试 3 次，指数退避
