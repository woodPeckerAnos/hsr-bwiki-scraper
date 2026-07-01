# bwiki-scraper

崩坏：星穹铁道 [BWIKI](https://wiki.biligame.com/sr/) 爬虫，抓取角色、光锥、遗器套装的**详细信息**，输出 Wiki 原生 JSON。

## 项目简介

本工具通过 MediaWiki API 从 BWIKI 获取页面 HTML，解析为结构化 JSON 文件，存放于 `data/` 目录。输出格式为 Wiki 原生 schema，**不**直接写入 `simulator/data/`。

### 数据来源与合规

- 数据来源：[崩坏：星穹铁道 BWIKI](https://wiki.biligame.com/sr/)
- 内容协议：[CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)
- 爬虫仅用于个人/研究用途，默认限速 1 请求/秒

## 环境要求

- Rust 1.70+（推荐 stable）
- `cargo` 工具链

## 快速开始

```bash
cd projects/bwiki-scraper

# 编译
cargo build --release

# 抓取单个条目（调试）
cargo run -- one --kind character --title "千冶•刃"

# 抓取全部三类实体
cargo run -- all

# 增量抓取（revid 未变则跳过）
cargo run -- all --resume
```

## CLI 命令

| 命令 | 说明 |
|------|------|
| `all` | 抓取角色 + 光锥 + 遗器，生成 `data/catalog.json` |
| `characters` | 仅抓取角色（Category:角色） |
| `light-cones` | 仅抓取光锥（Category:光锥） |
| `relic-sets` | 仅抓取遗器（Category:遗器） |
| `one --kind <type> --title <标题>` | 抓取单个 Wiki 页面 |

### 全局参数

| 参数 | 默认值 | 说明 |
|------|--------|------|
| `--output <dir>` | `data` | 输出目录 |
| `--resume` | false | 增量模式，revid 未变跳过 |

### 示例

```bash
# 抓取光锥详情
cargo run -- one --kind light-cone --title "如果时间是一朵花"

# 抓取遗器套装
cargo run -- one --kind relic-set --title "千星荟萃之城"

# Release 构建后
./target/release/bwiki-scraper all --output ./data
```

## 输出目录

```
data/
├── catalog.json          # 索引：所有已抓取条目
├── characters/           # 角色 JSON（文件名 = slug）
├── light_cones/          # 光锥 JSON
└── relic_sets/           # 遗器套装 JSON
```

文件命名：使用 Wiki 标题作为 slug（如 `千冶•刃.json`）。

## 文档索引

| 文档 | 内容 |
|------|------|
| [docs/architecture.md](docs/architecture.md) | 模块架构、数据流 |
| [docs/data-schema.md](docs/data-schema.md) | 输出 JSON 字段说明 |
| [docs/mediawiki-api.md](docs/mediawiki-api.md) | BWIKI API 端点 |
| [docs/development.md](docs/development.md) | 开发、测试、调试指南 |

## API 文档（rustdoc）

```bash
cargo doc --open
```

## 测试

```bash
cargo test
```

集成测试使用 `tests/fixtures/` 中的 HTML 快照，**不连接外网**。

## 与 simulator 的关系

- `bwiki-scraper`：从 BWIKI 采集 Wiki 原生详细数据
- `simulator/data/`：来自 hsr-optimizer 的结构化 L0 数据

两者 schema 不同、职责分离。若需对接 simulator，可另建转换脚本（不在本项目范围）。

## 技术栈

| 用途 | Crate |
|------|-------|
| HTTP | reqwest + tokio |
| HTML 解析 | scraper |
| CLI | clap |
| 序列化 | serde + serde_json |
| 错误处理 | anyhow + thiserror |
