
+++
title = "arabesque"
description = "A calm, accessible, bidirectional theme built on the Arabesque design system: English and Arabic, light and dark, from the start."
template = "theme.html"
date = 2026-12-05T00:21:37Z

[taxonomies]
theme-tags = ['blog', 'documentation', 'multilingual', 'rtl', 'accessible', 'dark-mode', 'responsive', 'search']

[extra]
created = 2026-12-05T00:21:37Z
updated = 2026-12-05T00:21:37Z
repository = "https://github.com/ArabesqueLabs/zola-theme-arabesque.git"
homepage = "https://github.com/ArabesqueLabs/zola-theme-arabesque"
minimum_version = "0.23.0"
license = "MIT"
demo = "https://arabesquelabs.github.io/zola-theme-arabesque/"

[extra.author]
name = "Mosab Ibrahim"
homepage = "https://mosab.co.uk"
+++        

<img src="https://raw.githubusercontent.com/ArabesqueLabs/zola-theme-arabesque/main/static/arabesque/theme/logo.svg" width="72" height="72" alt="">

# Arabesque for Zola

A theme for [Zola](https://www.getzola.org), based on the [Arabesque design system](https://github.com/ArabesqueLabs/design-system): calm, accessible (WCAG 2.2 AA as a floor), and bidirectional, in English and Arabic, light and dark, from the start.

**[Live demo](https://arabesquelabs.github.io/zola-theme-arabesque/)** · [Guide](https://arabesquelabs.github.io/zola-theme-arabesque/docs/) · [In Arabic](https://arabesquelabs.github.io/zola-theme-arabesque/ar/) · [A landing page](https://arabesquelabs.github.io/zola-theme-arabesque/landing/) · [A contact page](https://arabesquelabs.github.io/zola-theme-arabesque/contact/) · [A résumé](https://arabesquelabs.github.io/zola-theme-arabesque/resume/)

<p>
  <img src="https://raw.githubusercontent.com/ArabesqueLabs/zola-theme-arabesque/main/screenshots/light.png" width="49%" alt="The demo's home page in English, in the light theme: the header, the hero on the drawn pattern with a title, a lede and links, and the latest posts.">
  <img src="https://raw.githubusercontent.com/ArabesqueLabs/zola-theme-arabesque/main/screenshots/dark.png" width="49%" alt="The same home page in Arabic, in the dark theme, laid out right to left.">
</p>

- **Templates for a whole site:** a home page with a hero on the drawn pattern; sections that list their pages (dated, as articles; otherwise, as a list), paginated; pages with "On this page", breadcrumbs, terms and the pages either side; projects as cards; tags; an archive by year; search; and a page for when something isn't found.
- **Landing pages:** a hero, then sections you list in front matter, in order: features, logos, figures, steps, testimonials, a team, pricing with a monthly and yearly switch, questions and a call to action. No template code to write; the home page takes them too.
- **Contact and résumé pages:** ways to reach you, offices with maps that load on request, and forms sent to a form service and checked as GOV.UK's are; a résumé with timelines and skills that prints to a clean PDF.
- **Bidirectional:** each language has its own address and the header links each page to its translation. Right-to-left languages mirror, with logical properties only; numbers, code and the pattern don't.
- **Light and dark:** follows the reader's system, with a button that cycles through system, light and dark; the choice is remembered, with no flash.
- **Twenty components for Markdown:** notices, disclosures, quotes, figures, stats, steps, timelines, calls to action, galleries, separators, Mermaid diagrams, and YouTube, PDF, Gist and Instagram embeds.
- **Nothing from elsewhere, unless you embed it:** the fonts, CSS and scripts are in the theme. No tracking, no framework. The script only adds to pages that already work without it.

## Install

Zola 0.23 or later. In your site:

```sh
git submodule add https://github.com/ArabesqueLabs/zola-theme-arabesque.git themes/arabesque
git -C themes/arabesque checkout v0.2.0   # a version, rather than whatever main is
```

Each version is a tag; the [changelog](https://github.com/ArabesqueLabs/zola-theme-arabesque/blob/main/CHANGELOG.md) says what changed in each, and what to do when you move to it.

Then in `config.toml`:

```toml
theme = "arabesque"

# Footnotes at the foot of the page, each with a link back to where it's cited.
[markdown]
bottom_footnotes = true

# Code in the design system's syntax colours, light and dark, as the theme button says.
[markdown.highlighting]
light_theme = "arabesque-light"
dark_theme = "arabesque-dark"
extra_themes = ["themes/arabesque/highlighting/arabesque-light.json", "themes/arabesque/highlighting/arabesque-dark.json"]
add_color_scheme = false
```

To see every template working, in English and Arabic, see the [live demo](https://arabesquelabs.github.io/zola-theme-arabesque/), or clone this repository and run `zola serve` in it: the repository is itself the demo site.

```sh
git clone https://github.com/ArabesqueLabs/zola-theme-arabesque.git
cd zola-theme-arabesque && zola serve
```

## Configure

The defaults are in [`theme.toml`](https://github.com/ArabesqueLabs/zola-theme-arabesque/blob/main/theme.toml). To change one, set the same key under `[extra]` in your `config.toml`: tables merge key by key, so you only write what differs. A menu and a home page to start:

```toml
[[extra.menu.en]]
name = "Blog"
url = "@/blog/_index.md"

[extra.home]
section = "blog/_index.md"   # the section whose latest pages the home page lists
pattern = true               # the drawn pattern behind the hero
```

and, in `content/_index.md`:

```toml
+++
title = "My site"
description = "One sentence that says what this is."

[extra.hero]
actions = [{ name = "Read the blog", url = "@/blog/_index.md" }]
+++
```

The guide has the rest, each with screenshots: [Configuration](https://arabesquelabs.github.io/zola-theme-arabesque/docs/configuration/) (header, home page, pages, footer, sharing, search), [Writing](https://arabesquelabs.github.io/zola-theme-arabesque/docs/writing/) (sections, pages, projects, archive, search), [Landing pages](https://arabesquelabs.github.io/zola-theme-arabesque/docs/landing/), [Contact and résumé pages](https://arabesquelabs.github.io/zola-theme-arabesque/docs/pages/) (and forms), [Components](https://arabesquelabs.github.io/zola-theme-arabesque/docs/components/) and [Languages](https://arabesquelabs.github.io/zola-theme-arabesque/docs/languages/). The demo's [`config.toml`](https://github.com/ArabesqueLabs/zola-theme-arabesque/blob/main/config.toml) sets every key, so it doubles as a full example.

## Change a template

Copy it to your site's `templates/` with the same name; or extend the theme's and replace a block (`title`, `head`, `top`, `main`, `scripts`):

```jinja
{%/* extends "arabesque/templates/page.html" */%}
{%/* block scripts */%}<script src="/my.js" defer></script>{%/* endblock */%}
```

A component works the same way: write one of the same name in your site's `templates/`, and yours is used instead.

## Inside

```
templates/              the templates, partials/ and components/
highlighting/           the code's colours, light and dark, as Zola highlighting themes
static/arabesque/       the design system, copied unchanged: arabesque.css, icons.svg, fonts/, js/ (VERSION says which)
static/arabesque/theme/ the theme's own: theme.css (layout, Markdown, syntax colour), theme.js, search.js, favicon.svg
config.toml, content/   the demo site (used only when you serve this repository itself)
scripts/vendor-arabesque.sh   copies a released design system version into static/arabesque/
scripts/screenshots.mjs       takes the demo's screenshots, the README's and the gallery's
```

`theme.css` follows the design system's rules: tokens only, logical properties only. Its classes start `zt-`; the system's, `al-`. It's unlayered, so it wins over the system's layers, and your own `extra.stylesheets` win over both.

To move to a newer design system: `scripts/vendor-arabesque.sh 0.10.0`, then read its [changelog](https://github.com/ArabesqueLabs/design-system/blob/main/CHANGELOG.md): before 1.0, a minor version may rename or remove classes.

To release a version: each change adds a line under **Unreleased** in [`CHANGELOG.md`](https://github.com/ArabesqueLabs/zola-theme-arabesque/blob/main/CHANGELOG.md) as it lands. To release, that section becomes the version, with its date, and a new empty **Unreleased** goes above it, with the links at the foot updated; then tag the commit (`jj tag set v0.3.0 -r <commit>`), push the tag, and make a GitHub release with that section as its notes. A contribution from someone else gets a thank-you in its version's notes, and a line under **Thanks** below.

## Thanks

To the people who've made the theme better:

- [Max Maass](https://github.com/malexmave): `rel="me"` links, so profiles elsewhere can show the site as verified ([#7](https://github.com/ArabesqueLabs/zola-theme-arabesque/pull/7)); a robots tag for each page ([#8](https://github.com/ArabesqueLabs/zola-theme-arabesque/pull/8)); and the sizes of social images, with large ones scaled down ([#9](https://github.com/ArabesqueLabs/zola-theme-arabesque/pull/9)).

A merged pull request adds you here, and to the [changelog](https://github.com/ArabesqueLabs/zola-theme-arabesque/blob/main/CHANGELOG.md) under the version it's in. And thanks to everyone who [reports a problem](https://github.com/ArabesqueLabs/zola-theme-arabesque/issues): it's how the theme gets better for the next person.

## Licence

The theme is [MIT licensed](https://github.com/ArabesqueLabs/zola-theme-arabesque/blob/main/LICENSE), as is the design system's code in
`static/arabesque/` ([its licence](https://github.com/ArabesqueLabs/zola-theme-arabesque/blob/main/static/arabesque/LICENSE)). The fonts keep
their own licences, the SIL Open Font License 1.1, whose texts are beside them
in `static/arabesque/fonts/`. 

        