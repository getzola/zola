
+++
title = "awwweb"
description = "Minimal black-and-white Zola theme for a studio portfolio and blog, with pill navigation, color-swatch galleries, taxonomies, and client-side search."
template = "theme.html"
date = 2026-12-13T13:46:38+02:00

[taxonomies]
theme-tags = ['portfolio', 'blog', 'minimal', 'studio']

[extra]
created = 2026-12-13T13:46:38+02:00
updated = 2026-12-13T13:46:38+02:00
repository = "https://github.com/sergeyieffe/awwweb-theme-for-zola.git"
homepage = ""
minimum_version = "0.19.0"
license = "MIT"
demo = ""

[extra.author]
name = "Awwweb"
homepage = ""
+++        

# Awwweb

Minimal black-and-white Zola theme for a studio portfolio and blog, featuring pill navigation, optional dark mode, color-swatch project galleries, tag/category taxonomies, and client-side Elasticlunr search.

This repository is also a working demo site, following the [Zola theme development guidelines](https://www.getzola.org/documentation/themes/creating-a-theme/): `theme.toml` holds the theme metadata and `config.toml` + `content/` provide the example site.

## Preview locally

```sh
zola serve
```

## Development and checks

The Nix flake provides Zola and [Just](https://just.systems/) in a development shell. With Nix installed, run:

```sh
nix develop
just --list
just test
```

If your Nix installation does not enable flakes yet, enable the `nix-command` and `flakes` experimental features first. You can also run a recipe without entering the shell:

```sh
nix develop -c just test
```

The `test` recipe runs `zola check --skip-external-links`, then builds into a temporary directory and checks that the home, About, blog, and works pages and the search index were generated. Skipping external link checks keeps the basic check reliable offline; Zola still checks the site build and internal Markdown links. The temporary build leaves `public/` untouched.

Other recipes:

- `just check` — validate the site and its internal Markdown links.
- `just build` — build the site into `public/`.
- `just serve` — start Zola’s local preview server.

The flake follows `nixos-unstable`. The first Nix invocation creates `flake.lock`; keep that file with the project to pin the resolved tool versions.

## Installation

1. Clone or copy this directory into your site's `themes/` folder:

```sh
git clone <repo-url> themes/awwweb-zola-theme
```

2. Enable the theme in your site's `config.toml`:

```toml
theme = "awwweb-zola-theme"
```

3. Copy the `[taxonomies]`, `[search]`, and `[extra]` sections from `config.toml` into your own `config.toml` as needed.

## Configuration (`[extra]`)

All options under `[extra]` in `config.toml` are optional:

| Key | Description | Default |
| --- | --- | --- |
| `logo_text` | Header wordmark text | `"awwweb"` |
| `dark` | Set `true` for black background / white text | `false` |
| `footer_text` | Footer credit text after the current year | `"Awwweb theme"` |
| `blog_path` | Path to the blog section (used by sidebar/tag/footer links) | — |
| `works_path` | Path to the projects section (used by home gallery/pills/footer) | — |
| `menu` | List of `{ name, path }` or `{ name, url }` for top navigation | `[]` |
| `footer_links` | List of `{ name, path }` or `{ name, url }` in the footer | `[]` |

### Templates & Feeds

- Search (`elasticlunr_javascript`) is enabled automatically when `build_search_index = true` in `config.toml` and omitted cleanly when `false`.
- Atom feed auto-discovery is added to `<head>` when `generate_feeds = true`.

Override any template by placing a file at the same path in your site's `templates/` directory, or extend `base.html` using its blocks:

- **Blocks in `templates/base.html`:** `head`, `title`, `extra_head`, `header`, `nav`, `content`, `footer`, `scripts`
- **Page & section templates:**
  - `index.html` — Home page (optional `extra.works_path` swatch gallery, `extra.slides` carousel, `extra.columns` pillars, `extra.closing`, `extra.newsletter`)
  - `blog.html` & `page.html` — Paginated blog index and single post view with `partials/blog-side.html`
  - `works.html` & `project.html` — Project gallery with `partials/category-pills.html` live filtering and individual project pages
  - `about.html` — Content page with optional interactive `extra.swatches` gallery
  - `services.html` — Multi-column layout (`extra.columns` with `title`, `items`, optional `image`, `alt`, `url`)
  - `sitemap.html` — Generated site map from `extra.menu` and `extra.footer_links`
  - `section.html` & `404.html` — Generic section and not-found page
  - `tags/list.html`, `tags/single.html`, `categories/list.html`, `categories/single.html` — Taxonomy templates

## License

MIT — see [LICENSE](LICENSE).

        