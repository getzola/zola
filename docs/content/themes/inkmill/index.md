
+++
title = "inkmill"
description = "A clean Zola blog theme with light/dark mode, search, component-based KaTeX, ECharts, Mermaid and Tera content components."
template = "theme.html"
date = 2026-12-21T16:26:35+08:00

[taxonomies]
theme-tags = ['blog', 'dark-mode', 'search', 'katex', 'mermaid', 'echarts', 'components']

[extra]
created = 2026-12-21T16:26:35+08:00
updated = 2026-12-21T16:26:35+08:00
repository = "https://github.com/Angel-Hair/inkmill.git"
homepage = "https://github.com/Angel-Hair/inkmill"
minimum_version = "0.23.6"
license = "MIT"
demo = "https://angel-hair.github.io/inkmill/"

[extra.author]
name = "inkmill contributors"
homepage = "https://github.com/Angel-Hair/inkmill"
+++        

<div align="center">
<img src="./screenshot.png" alt="inkmill-主题首页预览图" width="900" />
</div>

# inkmill

[![CI](https://github.com/Angel-Hair/inkmill/actions/workflows/ci.yml/badge.svg)](https://github.com/Angel-Hair/inkmill/actions/workflows/ci.yml) · [在线 Demo](https://angel-hair.github.io/inkmill/)

一个基于 [Zola](https://www.getzola.org/) 的博客主题，支持亮/暗主题、分类与标签、站内搜索、KaTeX、ECharts、Mermaid 以及多种内容组件。

## 特性

- 亮 / 暗主题切换，带首屏防闪烁与系统主题跟随
- 首页个人简介、文章归档分页、分类卡片、标签云
- Fuse.js 站内搜索（中文可用）
- Markdown 脚注与悬停提示
- **组件化 KaTeX**：只渲染 `inkmill.math` 组件，组件内部自动保护公式内容
- ECharts（含 GL）、Mermaid 图表
- 图片 Lightbox、文章 TOC 与滚动高亮
- Giscus 评论（配置 `repo_id` 后启用，自带 inkmill 风格亮/暗主题）
- 内容组件：`admonition`、`card`、`stats`、`timeline`、`table`、`echarts`、`mermaid`、`math`
- 完整 SEO / Open Graph / Twitter Card / JSON-LD 元数据

## 环境要求

- Zola **0.23.6** 或更高版本（Tera 2）

> 0.22.x 可尝试使用 tag `v0.1.0-zola-0.22.1` ，但该版本为本项目开发过程中遗弃的旧版实现，并不提供支持。

## 作为主题使用

在站点根目录执行：

```bash
git submodule add https://github.com/Angel-Hair/inkmill.git themes/inkmill
git submodule update --init --recursive
```

然后在站点的 `config.toml` 顶层（必须在任何 `[table]` 之前）添加：

```toml
theme = "inkmill"
```

站点需要保留自己的：

- `config.toml`（或 Zola 0.23 的 `zola.toml`）：站点信息与 `[extra]` 配置
- `content/`：`content/_index.md`、`content/posts/_index.md` 与文章
- `static/`：自己的头像、favicon 等站点素材
- `templates/`：可选的按站点覆盖（与主题同路径即可覆盖）

主题会在 `theme.toml` 的 `[extra]` 中提供默认配置，站点配置中的同名项优先。可以直接参考根目录的 `config.toml` 与 `content/` 作为起点。

### 必需的 section 结构

主题的首页模板假定存在文章 section：

- `content/_index.md`：`template = "index.html"`
- `content/posts/_index.md`：`template = "index.html"`，通常设置 `paginate_by`
- `content/about/index.md`：可选，使用 `template = "page.html"`

## 内容组件

所有内容组件都在 `templates/components.html` 中定义，统一使用 `inkmill.` 命名空间。组件在 Markdown 解析之前执行，组件输出中的 HTML 必须保持顶格，避免被 Markdown 当作代码块。

组件调用语法：

- 无 body：`{{/*<inkmill.组件名 参数 />*/}}`
- 有 body：`{%/* <inkmill.组件名 参数> */%}内容{%/* </inkmill.组件名> */%}`
- 非字符串参数使用花括号：`gl={true}`

需要访问当前页面路径的组件（`card`、`table`、`echarts`）通过 Tera implicit parameter `@page` 自动取得当前页面，调用时不需要手动传 `page`。

| 组件 | 用途 | 关键参数 |
|---|---|---|
| `inkmill.admonition` | 提示框 | `type`（必填）、`title` |
| `inkmill.card` | 信息卡 | `title`（必填）、`left`、`type`、`color` |
| `inkmill.stats` | 统计卡片 | YAML body：`value`、`label`、`color` |
| `inkmill.timeline` | 时间线 | YAML body：`year`、`description`；`color` |
| `inkmill.table` | CSV/TOML 表格 | `src`（必填） |
| `inkmill.echarts` | ECharts 图表 | `src`（必填）、`width`、`height`、`gl` |
| `inkmill.mermaid` | Mermaid 图表 | body；`width`、`height` |
| `inkmill.math` | KaTeX 公式 | body；`inline` |

完整参数、YAML body 结构与示例见 [docs/components.md](https://github.com/Angel-Hair/inkmill/blob/main/docs/components.md)；可运行示例见 [Demo 文章源码](https://github.com/Angel-Hair/inkmill/blob/main/content/posts/demo/index.md)。

## 配置项

`[extra]` 中的主要字段：

| 字段 | 说明 | Demo 配置 |
|---|---|---|
| `avatar` | 首页头像路径 | `/images/avatar.svg` |
| `favicon` | 站点图标 | `/favicon.svg` |
| `home_recent_posts` | 首页最近文章数，`0` 隐藏 | `4` |
| `post_show_author` / `post_show_date` / `post_show_category` | 文章头部元信息开关 | `true` |
| `katex_enable` | 是否加载 KaTeX 与 `math.js` | `true` |
| `nav_items` | 导航项 `{ name, url }` | Posts / Categories / Tags / About |
| `social_links` | 首页社交链接 `{ name, url, icon }`，icon 支持 `blog` / `category` / `qq` / `github` | GitHub / Zola |
| `giscus_repo` / `giscus_repo_id` / `giscus_category` / `giscus_category_id` | Giscus 评论配置，`repo_id` 留空不显示评论区 | 留空 |
| `giscus_theme_light` / `giscus_theme_dark` | Giscus 亮/暗主题。可填 Giscus 内置主题名、以 `/` 开头的站内 CSS 路径或完整 URL | `/giscus/light.css` / `/giscus/dark.css` |
| `[extra.seo]` | `locale`、`default_image` 与站长验证 token | 见 Demo 配置 |

`theme.toml` 的 `[extra]` 中提供主题默认值，消费方可在自己的配置中覆盖。

开启 Giscus 前需要准备一个**公开**仓库，启用 Discussions、安装 Giscus GitHub App，并填入对应的 repo/category ID。

主题自带 `static/giscus/light.css` 和 `static/giscus/dark.css` 两套自定义主题，首次加载会按页面当前主题选择，切换亮/暗主题时通过 postMessage 同步。自定义主题 CSS 由 Giscus 的跨域 iframe 加载，所以会以绝对 URL 形式输出；GitHub Pages 默认返回 `Access-Control-Allow-Origin: *`，可直接使用。

## 注意

- 搜索索引按当前语言输出为 `search_index.<lang>.js`（由 `default_language` 决定），模板通过 `lang` 自动引入；站点需要按内容语言设置 `default_language`。使用 `fuse_javascript` 时无需额外词干文件；中文/日文的 Elasticlunr 分词需要自行编译带 `indexing-zh` / `indexing-ja` 特性的 Zola。
- 主题 Demo 默认 `base_url = "https://example.com"`；模板支持带路径的 `base_url`，可用于 GitHub Pages 项目页等子路径部署。
- `static/giallo-*.css` 由 Zola 构建生成，不需要纳入版本控制。
- Zola 0.23 仍兼容 `config.toml`，也支持 `zola.toml`；本主题不强制重命名配置文件。

## 目录结构

```text
.
├── config.toml          # Demo 站点配置
├── content/             # Demo 文章与页面
├── sass/                # 主题样式
├── static/              # 主题 JS 与 Demo 占位素材
├── templates/           # 主题模板与 components.html
├── docs/                # 内容组件语法与参数说明
├── theme.toml           # Zola 主题元数据与默认配置
├── LICENSE              # MIT
├── THIRD_PARTY_NOTICES.md
└── README.md
```

## 致谢

- 设计灵感参考 [hexo-theme-Chic](https://github.com/Siricee/hexo-theme-Chic)（作者 Siricee）。
- 首页社交图标来自 [Bootstrap Icons](https://github.com/twbs/icons)，MIT 许可，详见 `THIRD_PARTY_NOTICES.md`。

## License

本仓库中的主题源码与 Demo 站点内容采用 [MIT](LICENSE) 许可，除非另有说明。

第三方资产遵循各自许可证，详见 `THIRD_PARTY_NOTICES.md`。

        