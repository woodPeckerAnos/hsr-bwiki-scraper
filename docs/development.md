# 开发指南

## 本地环境

```bash
cd projects/bwiki-scraper
cargo build
cargo test
cargo clippy
```

## 调试单页

```bash
# 抓取并写入 data/
cargo run -- one --kind character --title "千冶•刃"

# 查看输出
cat data/characters/千冶•刃.json | head -50
```

## 更新测试 Fixture

当 Wiki 页面结构变更时，需更新 `tests/fixtures/` 中的 HTML 快照：

```bash
# 拉取最新 HTML（需网络）
curl -s "https://wiki.biligame.com/sr/api.php?action=parse&page=千冶•刃&format=json&prop=text|revid" \
  | python3 -c "
import json, sys
d = json.load(sys.stdin)['parse']
open('tests/fixtures/character_qianye_ren.html','w').write(d['text']['*'])
json.dump({'title':d['title'],'pageid':d.get('pageid'),'revid':d.get('revid')}, open('tests/fixtures/character_qianye_ren.meta.json','w'), ensure_ascii=False, indent=2)
"
```

Fixture 文件：

| 文件 | 对应实体 |
|------|----------|
| `character_qianye_ren.html` | 角色：千冶•刃 |
| `light_cone_if_time_is_a_flower.html` | 光锥：如果时间是一朵花 |
| `relic_set_thousand_stars.html` | 遗器：千星荟萃之城 |

## 添加新 Parser 字段

1. 在 `src/models.rs` 添加 struct 字段
2. 在对应 `parsers/*.rs` 中从 h2 区块 / wikitable 提取
3. 更新 `docs/data-schema.md`
4. 在 `tests/parser_fixtures.rs` 添加断言

## 常见解析失败排查

| 现象 | 可能原因 | 处理 |
|------|----------|------|
| 找不到 h2 区块 | Wiki 改版，标题变更 | 用 `utils::list_h2_headings` 查看实际标题 |
| wikitable 为空 | selector 不匹配 | 检查 HTML 中 table class/id |
| 中文截断 panic | 字节索引切 UTF-8 | 使用字符边界或 `chars()` |
| Category 条目遗漏 | 分页未处理 | 检查 `cmcontinue` 逻辑 |

## 代码注释规范

- 所有 `pub` API 需写 `///` rustdoc（中文）
- 每个源文件顶部用 `//!` 说明模块职责
- 非显而易见的 selector / 边界分支加行内 `//` 注释

生成文档：

```bash
cargo doc --open
```

## 全量抓取注意事项

- 全量约 300 页，限速 1 req/s 约需 **5–10 分钟**
- 建议使用 `--resume` 避免重复抓取
- 输出 JSON 默认 gitignore，按需提交或备份

## 项目结构速查

```
src/
├── main.rs           # CLI
├── lib.rs            # 模块导出
├── client.rs         # API 客户端
├── crawl.rs          # 调度
├── models.rs         # 数据模型
├── error.rs          # 错误类型
├── utils.rs          # HTML 工具
└── parsers/
    ├── character.rs
    ├── light_cone.rs
    └── relic_set.rs
```
