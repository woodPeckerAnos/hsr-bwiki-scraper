# MediaWiki API 说明

BWIKI 基于 MediaWiki，本爬虫使用以下 API 端点。

基础 URL：`https://wiki.biligame.com/sr/api.php`

## 1. 页面解析（action=parse）

获取页面渲染后的 HTML。

### 请求

```
GET /sr/api.php?action=parse&page={标题}&format=json&prop=text|revid
```

| 参数 | 说明 |
|------|------|
| `page` | Wiki 页面标题（URL 编码），如 `千冶•刃` |
| `prop` | `text` 返回 HTML，`revid` 返回 revision id |

### 响应结构（serde 对应）

```json
{
  "parse": {
    "title": "千冶•刃",
    "pageid": 37834,
    "revid": 97389,
    "text": { "*": "<div>…HTML…</div>" }
  }
}
```

对应 Rust struct：`client::ParsedPage`

## 2. 分类成员（action=query&list=categorymembers）

列出 Category 下所有页面，用于发现条目列表。

### 请求

```
GET /sr/api.php?action=query&list=categorymembers
    &cmtitle=Category:角色&cmlimit=500&format=json
```

分页：响应含 `continue.cmcontinue` 时，追加 `&cmcontinue={token}` 继续请求。

### Category 与实体类型

| Category | 实体类型 | 约数量 |
|----------|----------|--------|
| `Category:角色` | 角色 | ~87 |
| `Category:光锥` | 光锥 | ~162 |
| `Category:遗器` | 遗器套装 | ~58 |

### 响应结构

```json
{
  "query": {
    "categorymembers": [
      { "pageid": 14808, "ns": 0, "title": "阿格莱雅" }
    ]
  },
  "continue": { "cmcontinue": "…" }
}
```

## 限速与 User-Agent

| 约定 | 值 |
|------|-----|
| User-Agent | `star-rail-compute-on/bwiki-scraper` |
| 请求间隔 | ≥ 1 秒 |
| 重试 | 最多 3 次，指数退避 2s/4s |
| 超时 | 60 秒 |

## 图鉴页 links（备用）

```
GET /sr/api.php?action=parse&page=光锥图鉴&format=json&prop=links
```

可用于校验 Category 列表完整性，首版不作为主路径。

## 参考链接

- [MediaWiki API: parse](https://www.mediawiki.org/wiki/API:Parse)
- [MediaWiki API: categorymembers](https://www.mediawiki.org/wiki/API:Categorymembers)
- [BWIKI 角色图鉴](https://wiki.biligame.com/sr/%E8%A7%92%E8%89%B2%E5%9B%BE%E9%89%B4)
