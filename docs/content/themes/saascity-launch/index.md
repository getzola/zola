
+++
title = "saascity-launch"
description = "Minimal, fast SaaS product launch landing page theme for Zola with feature grid, pricing tiers, launch checklist, and zero external JS dependencies."
template = "theme.html"
date = 2026-11-28T08:47:53-05:00

[taxonomies]
theme-tags = ['landing-page', 'saas', 'minimal', 'responsive', 'dark']

[extra]
created = 2026-11-28T08:47:53-05:00
updated = 2026-11-28T08:47:53-05:00
repository = "https://github.com/nyyhao/zola-saascity-launch.git"
homepage = "https://github.com/nyyhao/zola-saascity-launch"
minimum_version = "0.18.0"
license = "MIT"
demo = ""

[extra.author]
name = "SaaSCity"
homepage = "https://saascity.io"
+++        

# saascity-launch

A minimal, fast SaaS product launch landing page theme for [Zola](https://www.getzola.org/) with a TOML-driven hero, feature grid, pricing tiers, changelog, and launch checklist pages.

## Highlights

- **Zero external dependencies** — Pure semantic HTML and CSS with no Sass compilation or JavaScript runtime required.
- **Automatic light & dark mode** — Adapts cleanly to `prefers-color-scheme`.
- **TOML-configured sections** — Customize navigation, hero CTAs, feature cards, and pricing tiers directly in `config.toml`.
- **Launch-ready HTML** — Static HTML output designed to score cleanly with search engines, link preview bots, and launch directory scrapers.

## Installation

Add `saascity-launch` as a git submodule inside your Zola site:

```bash
git submodule add https://github.com/nyyhao/zola-saascity-launch.git themes/saascity-launch
```

Enable the theme in your site's `config.toml`:

```toml
theme = "saascity-launch"
```

## Configuration

Copy the `[extra]` section from `config.toml` into your site's `config.toml` to customize `brand`, `eyebrow`, `headline`, `subheadline`, `nav`, `features`, and `plans`.

Preview locally with:

```bash
zola serve
```

## Launch Resources

- [SaaSCity](https://saascity.io) — SaaS launch directory and discovery platform
- [SaaSCity MCP Server](https://saascity.io/mcp) — Run automated `check_launch_readiness` audits via `https://saascity.io/api/mcp`
- [Free robots.txt Generator](https://saascity.io/free-tools/robots-txt-generator) — Generate crawler rules for your Zola site
- [Free Domain Rating Checker](https://saascity.io/free-tools/domain-rating-checker) — Track your domain rating after launch

## License

MIT — see [LICENSE](LICENSE).

        