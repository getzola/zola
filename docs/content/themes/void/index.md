
+++
title = "void"
description = "A theme for notes, drawn with dots, dark or light with the system: series, tags, references and nearby notes, with no script file and no web font"
template = "theme.html"
date = 2026-12-28T20:32:40+09:00

[taxonomies]
theme-tags = ['blog', 'minimal', 'dark', 'light', 'series', 'math', 'multilingual', 'search']

[extra]
created = 2026-12-28T20:32:40+09:00
updated = 2026-12-28T20:32:40+09:00
repository = "https://github.com/1eedaegon/zola-theme-void.git"
homepage = "https://github.com/1eedaegon/zola-theme-void"
minimum_version = "0.23.0"
license = "MIT"
demo = "https://1eedaegon.github.io/zola-theme-void/"

[extra.author]
name = "1eedaegon"
homepage = "https://github.com/1eedaegon"
+++        

# void

A Zola theme for notes. It has a dark and a light color scheme, series, tags, automatic references and related notes, search, and English and Korean interface text. Pages load no external script, and no web font unless they hold KaTeX math.

[Demo](https://1eedaegon.github.io/zola-theme-void/) · [Starter template](https://github.com/1eedaegon/zola-void-starter) · [Install](https://github.com/1eedaegon/zola-theme-void#install) · [Write a note](https://github.com/1eedaegon/zola-theme-void#write-a-note) · [Configure](https://github.com/1eedaegon/zola-theme-void#configure) · [Optional features](https://github.com/1eedaegon/zola-theme-void#optional-features) · [한국어](https://github.com/1eedaegon/zola-theme-void/blob/main/README.ko.md)

![The homepage of the void theme](screenshot.png)

## Install

For a new site, create a repository from the [starter template](https://github.com/1eedaegon/zola-void-starter). It includes the theme, two sample notes and a GitHub Pages workflow.

For an existing site, add the theme as a submodule. Zola 0.23 or later is required.

```sh
git submodule add https://github.com/1eedaegon/zola-theme-void themes/void
```

Select the theme in `config.toml` and declare both taxonomies. Both are required even if you do not use series.

```toml
theme = "void"

generate_feeds = true
feed_filenames = ["atom.xml"]

taxonomies = [
    { name = "tags" },
    { name = "series" },
]
```

The homepage lists the pages of `content/posts`, newest first. Create `content/posts/_index.md` with `sort_by = "date"` in its front matter.

## Write a note

Only `title` is required.

```toml
+++
title = "On distributed memory"
date = 2026-11-30
updated = 2026-12-01
description = "A note on convergent replicated states."

[taxonomies]
tags = ["crdt", "memory"]
series = ["distributed systems"]

[extra]
series_order = 3
related = ["posts/locality.md"]
+++
```

| Field | Effect |
| --- | --- |
| `date`, `updated` | Shown under the title. `date` places the note in the homepage list |
| `description` | Shown under the title and used as the meta description. Without it, the first 160 characters of the text are used |
| `tags`, `series` | Taxonomy terms. A note belongs to at most one series |
| `series_order` | Position in the series |
| `related` | Notes to list first under *see also* |
| `toc` | `true` adds a collapsed table of contents |
| `image` | Link preview image for this note |

### References

External links in the text are the references. The theme appends a number to each external link and lists the links under the note in order of first appearance. A repeated URL keeps its number.

```md
A commutative merge is one property of a state-based CRDT, as the
[comprehensive study](https://inria.hal.science/inria-00555588 "A comprehensive study of Convergent and Commutative Replicated Data Types")
of them and the [paper that named them](https://inria.hal.science/inria-00609399) show.
```

The list shows the link title if there is one, otherwise the link text.

`[[extra.references]]` in the front matter is optional:

- An entry whose `url` matches a link sets the `title` shown for that link. Its number does not change.
- Any other entry is appended after the linked references, in front matter order. `url` can be omitted.

### Links

| Target | Syntax | Result |
| --- | --- | --- |
| Another note | `[text](@/posts/other.md)` | The build fails if the file is missing. The link counts toward the other note's *see also* list |
| An external page | `[text](https://example.org)` | Numbered and listed under references |

### See also

The list is generated. It shows up to five notes:

1. Notes named in `related`, in that order.
2. Notes that link to this one or share its tags, ranked by score. A tag used by fewer notes scores higher.

Notes of the same series are excluded because the series list already shows them.

### Figures

An image or a block of math alone in its paragraph is drawn on a dot grid. The theme styles the math that Zola, or a Zola fork, writes when the site is built: MathML (from math-core or typml) and KaTeX's HTML (from katex-rs). A page that holds some loads `math.css`, or KaTeX's stylesheet and fonts (KaTeX 0.19.1, woff2), and the other pages load neither.

```html
<math display="block"><msup><mi>e</mi><mrow><mi>i</mi><mi>π</mi></mrow></msup><mo>+</mo><mn>1</mn><mo>=</mo><mn>0</mn></math>
```

[Rendered example](https://1eedaegon.github.io/zola-theme-void/posts/writing/) · [A note with references and math](https://github.com/1eedaegon/zola-theme-void/blob/main/content/posts/memory.md) · [Demo source](https://github.com/1eedaegon/zola-theme-void/tree/main/content)

## Configure

Set these in the `[extra]` section of `config.toml`.

| Setting | Default | Use |
| --- | --- | --- |
| `posts_section` | `"posts/_index.md"` | Section listed on the homepage |
| `nav` | series, tags, about | Header links. Each has a `name` and a `url` (a site path or a full URL). A name for another language goes under its language code: `ko = "태그"` |
| `eyebrow` | `"notes"` | Label above the homepage title |
| `author` | `""` | Author of pages without `authors`. If empty and the site is served at `name.github.io`, `name` is used |
| `author_url` | `""` | Author profile URL. If empty on such a site, `https://github.com/name` is used |
| `image` | `""` | Link preview image: a file of the site or a full URL. If empty, `void-card.png` from the theme is used |
| `google_site_verification`, `naver_site_verification` | `""` | Verification codes from Google Search Console and Naver Search Advisor |
| `search_page` | `""` | Path of the search page, such as `"search.md"`. If set, the homepage shows a search field that submits to it |
| `home_limit` | `0` | Number of notes on the homepage. The rest are linked through the section page. `0` lists all |
| `toc` | `false` | `true` adds a table of contents to every note |
| `social` | `[]` | Small icons after the feed link in the footer: `{ name, url, icon }`. `icon` is `github`, `x`, `mastodon`, `bluesky`, `youtube`, `instagram`, `threads` or `mail`; anything else shows a link icon. The links carry `rel="me"` |

Colors for both schemes, the column width and the dot patterns are custom properties at the top of [`static/void.css`](https://github.com/1eedaegon/zola-theme-void/blob/main/static/void.css). To change them, copy the file to `static/void.css` in your site.

## Search engines

The theme generates the following without configuration.

| Output | Source |
| --- | --- |
| Title, meta description, canonical URL | Front matter, or the start of the text |
| Author and profile URL | `author` and `author_url`, or the GitHub account of a `name.github.io` site |
| Link preview image | `image`, or `void-card.png` |
| JSON-LD | `BlogPosting` with dates, tags, word count, series, position and citations. `WebSite` with a search action on the homepage. `BreadcrumbList` on every page |
| `sitemap.xml` | All pages except numbered pagination pages and the search page |
| `noindex` | The search page and the 404 page |
| `hreflang` | Translations of the page |

Registering the site with search engines is manual. Put the codes they give you in `google_site_verification` and `naver_site_verification`.

## Optional features

These are Zola features. Each is off until enabled in `config.toml`.

| Feature | Setting |
| --- | --- |
| Syntax highlighting for both schemes | `light_theme` and `dark_theme` under `[markdown.highlighting]` |
| Alerts (`> [!NOTE]`) | `github_alerts = true` under `[markdown]` |
| Definition lists | `definition_list = true` under `[markdown]` |
| Heading anchor links | `insert_anchor_links = "right"` under `[markdown]` |
| Pagination of a section, tag or series | `paginate_by` in the section's `_index.md`, or on the taxonomy |
| A feed per tag | `feed = true` on the taxonomy |
| Search | `build_search_index = true`, `index_format = "fuse_json"` under `[search]`, and a page with `template = "search.html"` |
| A second language | `[languages.ko]` with its taxonomies, and files named `note.ko.md` |

### Languages

Interface text is available in English and Korean. Other languages fall back to English. For a Korean-only site, set `default_language = "ko"`.

```toml
default_language = "en"

[languages.ko]
title = "void"
generate_feeds = true
build_search_index = true
taxonomies = [
    { name = "tags" },
    { name = "series" },
]
```

A translated note is a file next to the original (`writing.ko.md` next to `writing.md`). The section also needs `_index.ko.md`. The header links each page to its translations.

### Search

- Matching is by substring: a note matches when it contains every word typed. Korean nouns are found with particles attached.
- Tag and series pages get a search field limited to their notes. The tag and series index pages get a filter field.
- The index is downloaded once, when a search field is first focused. Typing makes no further requests.
- To reduce index size, set `truncate_content_length` under `[search]`.

[Code, alerts and contents](https://1eedaegon.github.io/zola-theme-void/posts/blocks/) · [Languages, pages and search](https://1eedaegon.github.io/zola-theme-void/posts/site/) · [A series on Zola](https://1eedaegon.github.io/zola-theme-void/series/using-zola/) · [Demo configuration](https://github.com/1eedaegon/zola-theme-void/blob/main/config.toml) · [Korean demo](https://1eedaegon.github.io/zola-theme-void/ko/)

## Scripts

Every page has two inline scripts for the color scheme switch. Search pages, tag pages and series pages have one more inline script for search. No script file is loaded. With scripts disabled, the page follows the system color scheme and search fields are hidden.

## Verification

| Check | Scope |
| --- | --- |
| Build | The demo site (English and Korean) with Zola 0.23.6 and with Zola's development branch. Both produce identical files |
| Gallery | `generate_docs.py` of getzola/themes processes the theme without error |
| Pages | A note with code, alerts and a table of contents in both schemes, the Korean homepage, a Korean note and a paginated tag, in Chrome 158 at 820 px |
| Color scheme | Tested in Chrome 158 over the DevTools protocol: follows the system, toggles on click, persists across pages, returns to following the system when the choice matches it, and highlighted code follows |
| Search | Tested the same way: multi-word search, Korean search, empty results, tag-scoped search, index filter |
| Metadata | A script checks that every demo page has a unique description and JSON-LD that parses. Rich result validators have not been run |

Not tested: other browsers, phones, screen readers.

Known limits:

- MathML is drawn by the browser with the system math font, so its appearance varies by device. KaTeX's HTML looks the same everywhere, at the cost of its fonts.
- Zola 0.23.6 does not convert LaTeX or Typst to MathML. Write MathML or generate it with another tool, as the [math note of the demo](https://1eedaegon.github.io/zola-theme-void/posts/math/) does.
- Typst code blocks are highlighted differently by the two Zola versions. The demo leaves its one Typst block unhighlighted.

## License

MIT.

        