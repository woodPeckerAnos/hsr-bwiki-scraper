# 输出 JSON Schema

本文档描述 `data/` 目录下三类实体的 JSON 字段。所有文件均含 `meta` 元数据块。

## 通用 meta 字段

| 字段 | 类型 | 说明 |
|------|------|------|
| `name` | string | 中文显示名 |
| `name_en` | string? | 英文名 |
| `slug` | string | 文件名安全标识 |
| `wiki_title` | string | MediaWiki 页面标题 |
| `wiki_url` | string | 完整 Wiki URL |
| `page_id` | number? | MediaWiki pageid |
| `rev_id` | number? | 页面 revision id |
| `scraped_at` | string | ISO 8601 UTC 时间戳 |
| `source` | string | `https://wiki.biligame.com/sr` |

---

## 角色 (`data/characters/{slug}.json`)

### profile（HashMap）

来自页面顶部 wikitable，键为中文标签：

| 常见键 | 说明 |
|--------|------|
| 稀有度 | 5星/4星 |
| 性别 | 男/女 |
| 命途 | 毁灭/巡猎/… |
| 战斗属性 | 火/冰/… |
| 阵营 | 星核猎手/… |
| 实装日期 | 2026年06月01日（4.3版本） |
| 角色定位 | 定位描述文本 |

### base_stats

```json
{
  "level_rows": [
    {
      "level": 80,
      "hp_before": 1358.0,
      "hp_after": null,
      "atk_before": 543.0,
      "atk_after": null,
      "def_before": 485.0,
      "def_after": null
    }
  ],
  "speed": 107.0,
  "max_energy": 160.0
}
```

**Wiki 映射**：h2「属性数据」→ `table#属性`

### eidolons

```json
[
  { "index": 1, "name": "我殁之前，我仍未成形", "effect": "…" }
]
```

**Wiki 映射**：h2「星魂」

### skills

```json
[
  {
    "kind": "basic",
    "name": "残锋，掠尽",
    "scaling_tables": [
      {
        "headers": ["详细属性", "LV1", "LV2", "…"],
        "rows": [{ "详细属性": "生命上限", "LV1": "25%", "…": "…" }]
      }
    ]
  }
]
```

**Wiki 映射**：h2「行迹」

### ascension_materials / stories / extras

见 Wiki 区块「角色晋阶材料」「角色故事」「其它信息」。

---

## 光锥 (`data/light_cones/{slug}.json`)

### profile

| 常见键 | 说明 |
|--------|------|
| 命途 | 同谐/毁灭/… |
| 稀有度 | 5星 |
| 技能名称 | 被动名 |
| 技能效果 | 被动描述（含叠影数值） |
| 获取途径 | 限定跃迁/… |

**Wiki 映射**：h2「基本信息」

### passive

```json
{
  "name": "希冀",
  "description": "使装备者的暴击伤害提高36%/42%/…",
  "superimposition_levels": []
}
```

### base_stats

```json
{
  "level_rows": [{ "等级": "80", "生命值": "1270", "…": "…" }],
  "summary": { "满级生命": "1270", "满级攻击": "529", "…": "…" }
}
```

**Wiki 映射**：h2「详细属性」+「基本信息」

---

## 遗器套装 (`data/relic_sets/{slug}.json`)

### profile

| 常见键 | 说明 |
|--------|------|
| 二件套效果 | 2pc 描述 |
| 四件套效果 | 4pc 描述（位面饰品通常为空） |
| 获取途径 | 差分宇宙/… |
| TAG | 标签列表 |
| 实装版本 | 4.1 |

### effects

```json
{
  "two_piece": "装备者施放追加攻击时，攻击力提高24%…",
  "four_piece": null
}
```

### lore

```json
[
  { "title": "千星城的传媒总部", "content": "位面球中封装着…" },
  { "title": "千星城的雇员凭证", "content": "…" }
]
```

**Wiki 映射**：h2「遗器来历」→ resp-tabs 面板

---

## catalog.json

```json
{
  "scraped_at": "2026-06-30T12:00:00Z",
  "source": "https://wiki.biligame.com/sr/",
  "characters": [
    { "slug": "千冶•刃", "name": "千冶•刃", "wiki_title": "千冶•刃", "rev_id": 12345 }
  ],
  "light_cones": [],
  "relic_sets": []
}
```

## Wiki 区块 → 字段映射总表

| h2 标题 | 角色 | 光锥 | 遗器 |
|---------|------|------|------|
| 属性数据 / 详细属性 | base_stats | base_stats | — |
| 基本信息 | profile | profile | profile + effects |
| 星魂 | eidolons | — | — |
| 行迹 | skills | — | — |
| 角色晋阶材料 / 晋阶材料 | ascension_materials | ascension_materials | — |
| 角色故事 / 光锥故事 | stories | story | — |
| 遗器来历 | — | — | lore |
| 搭配推荐 | — | related_characters | related_characters |
