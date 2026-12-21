
+++
title = "Linkita"
description = "A clean and elegant blog theme for Zola. Linkita is based on Kita and Hugo-Paper and is multilingual and SEO friendly."
template = "theme.html"
date = 2026-12-16T01:31:22+02:00

[taxonomies]
theme-tags = ['Blog', 'Multilingual', 'Responsive', 'SEO', 'Search']

[extra]
created = 2026-12-16T01:31:22+02:00
updated = 2026-12-16T01:31:22+02:00
repository = "https://github.com/salif/linkita.git"
homepage = "https://github.com/salif/linkita"
minimum_version = "0.23.6"
license = "MIT"
demo = "https://salif.github.io/linkita/"

[extra.author]
name = "Salif Mehmed"
homepage = "https://salif.eu"
+++        

# Linkita

A clean and elegant blog theme for [Zola](https://www.getzola.org/).
Based on [Kita](https://github.com/st1020/kita) and [Hugo-Paper](https://github.com/nanxiaobei/hugo-paper).

- Get started using the [quickstart repository](https://github.com/salif/linkita-start).
- Check out the [live preview](https://salif.github.io/linkita/) and [its source code](https://github.com/salif/linkita/tree/demo).
- Open bug reports and feature requests on [GitHub](https://github.com/salif/linkita/discussions).

## Features

- Multilingual
- Responsive design
- Social icons
- Dark mode
- Table of Contents
- Inject support
- Taxonomy support
- Projects page
- Archive page
- Admonition component
- Comments using [Giscus](https://giscus.app/)
- Mathematical notations using [KaTeX](https://katex.org/)
- Diagrams and charts using [Mermaid](https://mermaid.js.org/)
- Search support (elasticlunr_javascript)
- Relative URL support
- Author profiles
- Keyboard shortcuts

## Installation

The fastest way to create a new site is to use the
[linkita-start template](https://github.com/salif/linkita-start).
This gives you a complete blog setup with all essential configuration ready to go.

### Manual installation

0. Create a new Zola site if you haven't already:

```sh
zola init myblog
cd myblog
git init
```

1. Add the theme as a git submodule:

```sh
git submodule add -b main https://github.com/salif/linkita.git themes/linkita
```

If you don't want to use git submodules, you can clone the repository instead:

```sh
git clone -b main https://github.com/salif/linkita.git themes/linkita
```

2. Enable the theme in your `zola.toml` or `config.toml` file:

```toml ,name=zola.toml
theme = "linkita"
```

Place it near the `base_url` variable, not under `[extra]`.

3. Follow the instructions to [create content](https://salif.github.io/linkita/manual) on your site.

## Managing versions

If you installed the theme as a submodule, you can update it by running this command:

```sh
git submodule update --remote themes/linkita
```

There may be breaking changes that require manual intervention.  
If you use the `main` repo branch, check the
[CHANGELOG.md](https://github.com/salif/linkita/blob/main/CHANGELOG.md) file.

Use the `main` branch for Zola versions newer than `0.23.0`, and the `tera1` branch for older versions.
If you want to switch to another branch, e.g. to `main`, run these commands:

```sh
git submodule set-branch --branch main themes/linkita
git submodule update --remote themes/linkita
```

> [!NOTE]
> Linkita was previously hosted on Codeberg. If you are using the
> Codeberg repository, you need to switch to the GitHub repository.
> Additionally, the theme has been ported to a newer Zola version,
> which introduces breaking changes in the template engine.
> If you are using Zola v0.22.1 or older, read the instructions to
> [switch to v0.23](https://salif.github.io/linkita/update-2/).

## Usage

Linkita supports the following front matter variables.
All of them are optional. Set only the ones you need.

### YAML front matter

```yaml ,name=frontmatter
---
title: ""
description: ""
date: 
updated: 
taxonomies:
  categories:
  tags:
extra:
  comment: false
  math: false
  mermaid: false
  cover:
    image: ""
    alt: ""
---
```

### TOML front matter

```toml ,name=frontmatter
+++
title = ""
description = ""
# The date of the post
date = 2026-12-30
# The last updated date of the post
updated = 2026-12-31

[taxonomies]
categories = []
tags = []

[extra]
# Enable comments
comment = false
# Enable KaTeX support
math = false
# Enable Mermaid support
mermaid = false

[extra.cover]
# Path to the cover image.
# Use the filename of a page asset
# or a valid path for the get_url function
image = ""
# A description of the cover image
alt = ""
+++
```

### Other extra front matter variables

Linkita supports [additional `extra` variables, listed here](https://salif.github.io/linkita/extra-frontmatter/).

### Inject support

You can easily use template injection to add new features to your site without modifying the theme itself.

To use injects, add HTML files to the `templates/injects` directory.

The available inject points are: `head.html`, `head_end.html`, `header_nav.html`,
`body_start.html`, `body_end.html`, `page_start.html`, `page_end.html`, `footer.html`.

For example, you can add JavaScript files and CSS stylesheets to `templates/injects/head_end.html`.

### Keyboard shortcuts

| Action            | Shortcut                     |
| ----------------- | ---------------------------- |
| Home              | <kbd>Alt</kbd>+<kbd>\!</kbd> |
| Search            | <kbd>Alt</kbd>+<kbd>\/</kbd> |
| Toggle menu       | <kbd>Alt</kbd>+<kbd>\+</kbd> |
| Toggle dark mode  | <kbd>Alt</kbd>+<kbd>\$</kbd> |
| Go to prev page   | <kbd>Alt</kbd>+<kbd>\,</kbd> |
| Go to next page   | <kbd>Alt</kbd>+<kbd>\.</kbd> |
| Table of contents | <kbd>Alt</kbd>+<kbd>\=</kbd> |
| Skip to footer    | <kbd>Alt</kbd>+<kbd>\_</kbd> |

## Configuration

Copy and paste the examples into your `zola.toml` file
and comment out the variables you don't use instead of setting empty values.
All variables are optional.

```toml ,name=zola.toml
# The URL the site will be built for.
base_url = "https://example.com"

# The site theme to use.
theme = "linkita"

# The default language.
# "en" is for English.
default_language = "en"

# The default author for pages.
# See "extra.profiles".
author = "your_username"

# The site title.
# Will be in all page titles.
title = ""

# The site description.
# Used in feeds by default.
description = ""

# Automatically generate a feed.
# Default value: false
generate_feeds = true

# The filenames to use for the feeds.
# e.g. ["rss.xml"]
feed_filenames = ["atom.xml"]

# Build a search index from the pages and section content
# for "default_language".
# build_search_index = true
```

Zola has built-in support for taxonomies.
Linkita has special support for taxonomies named `tags`, `categories`, and `authors`.

```toml ,name=zola.toml
[[taxonomies]]
name = "categories"
feed = true
paginate_by = 4

[[taxonomies]]
name = "tags"
feed = true
paginate_by = 4

[[taxonomies]]
name = "authors"
feed = true
paginate_by = 4
```

You can add more languages by replacing `fr` in the following example with the language code:

```toml ,name=zola.toml
[languages.fr]
title = "Site title in French"
description = "Site description in French"
generate_feeds = true
feed_filenames = ["atom.xml"] # or ["rss.xml"]
build_search_index = true
taxonomies = [
    { name = "tags", feed = true, paginate_by = 4 }
]
```

By default, taxonomy pages are sorted in descending order by the number of posts.
You can customize this behavior using the `extra.taxonomy_sorting` variable:

```toml ,name=zola.toml
[extra.taxonomy_sorting]
# "ascending_frequency", "descending_frequency" or "name"
# Default value: "descending_frequency"
categories = "name"
tags = "descending_frequency"
authors = "name"
```

### General config

```toml ,name=zola.toml
[extra]
# Enable KaTeX math formula support globally.
# Default value: false
math = false

# Enable Mermaid support globally.
# Default value: false
mermaid = false

# Enable comments globally.
# Default value: false
comment = false

# Title separator.
title_separator = " | "

# The top menu.
# See "extra.menus".
header_menu_name = "menu_name"

# See "extra.menus".
menu_i18n = false

# If you disable default favicons, you can use
# the inject support to set your own favicons.
# Default value: false
disable_default_favicon = false

# Use a CDN for libraries like KaTeX.
# Default value: false
use_cdn = false

# Use relative URLs.
# This does not apply to content yet.
# Default value: false
relative_urls = false

# If you want to view the site without a web server
# set this and "relative_urls" to true.
# Default value: false
ugly_urls = false

# Prioritize the summary over the description.
# Default value: false
page_summary_on_paginator = false

# Reverse the order of prev and next post links.
# Default value: false
invert_page_navigation = false

# Enable table of contents on all pages.
# If not set, toc is enabled only on posts.
# If set to false, toc is disabled on all pages.
# Type: boolean or object
toc = true

# Header buttons.
# Valid values:
#  "site_title", "home_button", "theme_select", "theme_button",
#  "search_button", "translations_select", "translations_button".
# Can be set to an empty array.
# header_buttons = ["site_title", "theme_select", "search_button", "translations_select"]

# Information shown on post pages.
# Valid "when" values:
#  "date", "date_updated", "reading_time", "word_count", "authors", "tags", "".
# "prepend" and "append" are used when the value of "when" is defined for the page.
# e.g. [{when="", prepend="Page Info: "},{when="date",prepend="Published on "},{when="authors",prepend="By "}]
# page_info = [{ when="date" }, { when="date_updated", prepend="(", append=")" }, { when="reading_time" }]

# Information shown for posts on paginators.
# page_info_on_paginator = [{ when="date" }, { when="reading_time" }]
```

### Style config

```toml ,name=zola.toml
[extra.style]
# The custom background color.
bg_color = "#f4f4f5"
# The custom background color in dark mode.
bg_dark_color = "#18181b"

# Enable header blur.
header_blur = false

# The custom header color, applied only
# when "header_blur" is false.
header_color = "#e4e4e7"
# The custom header color in dark mode, applied only
# when "header_blur" is false.
header_dark_color = "#27272a"
```

### Menus

```toml ,name=zola.toml
[extra.menus]
menu_name = [
  { url = "@base/blog/", name = "Archive" },
  { url = "@base/categories/", name = "Categories" },
  { url = "@base/tags/", name = "Tags" },
  { url = "@base/about/", name = "About" },
]

# Example multilingual menu using `names`.
multilingual_menu_name = [
  { url = "@base/about/", names = { en = "About", fr = "About in French" } },
  { url = "@base/projects/", names = { en = "Projects", fr = "Projects in French" } },
  { url = "@base/blog/", names = { en = "Archive", fr = "Archive in French" } },
  { url = "@base/categories/", names = { en = "Categories", fr = "Categories in French" } },
  { url = "@base/tags/", names = { en = "Tags", fr = "Tags in French" } },
  { url = "@base/authors/", names = { en = "Authors", fr = "Authors in French" } },
]
```

To use a menu defined here, set `extra.header_menu_name`.

`@base` in `url` will be automatically replaced with the language-specific base URL.
You can use [Internal links](https://www.getzola.org/documentation/content/linking/#internal-links)
instead of `@base`.

If your site is multilingual, you can choose one of the following options or combine them:
1. Set `names` as in the `multilingual_menu_name` example.
2. Set `extra.menu_i18n` to `true` in order to use the `static/i18n/menu.json` file.
3. Set `header_menu_name` for each language using the language specific options.

### Profiles

```toml ,name=zola.toml
# Replace "your_username" with your username.
[extra.profiles.your_username]

# The URL of the avatar.
# e.g. "icons/github.svg"
avatar_url = ""

# A description of what is in the avatar.
avatar_alt = ""

# Invert avatar color in dark mode.
# Default value: false
avatar_invert = false

# Profile name.
# Default value: the username
name = ""

# Profile bio.
# Supports Markdown.
bio = ""

# Social icons.
# "name" should be the filename in "static/icons/*.svg" or
# an icon name from https://simpleicons.org/
# "url" supports "@base".
# Other variables: "urls", "title", "titles".
social = [
    { name = "bluesky", url = "https://bsky.app/profile/username" },
    { name = "github", url = "https://github.com/username" },
    { name = "email", url = "mailto:example@example.com" },
    { name = "rss", url = "@base/atom.xml" },
]

# Set if you have a Fediverse account.
#  handle – Your Fediverse handle.
#  domain – Your Fediverse instance.
#  url – Your Fediverse account URL. Optional.
# Example for @me@mastodon.social:
# { handle = "me", domain = "mastodon.social" }
fediverse_creator = { handle = "", domain = "" }

# The URL for the Open Graph image.
# Uses the get_url function, does not support @base.
og_image = ""

# A description of what is in the Open Graph image.
# Default value: ""
og_image_alt = ""

```

### Profile translations

Skip if your site is not multilingual.

```toml ,name=zola.toml
# For French. Replace "your_username" with your username.
[extra.profiles.your_username.languages.fr]

# A description of what is in the avatar.
avatar_alt = ""

# Profile name.
name = ""

# Profile bio.
# Supports Markdown.
bio = ""

# Social icons.
social = []
```

### The page footer

```toml ,name=zola.toml
[extra.footer]
# Replace with the correct year.
# Default value: the current year
since = 2025

# Replace with the URL of the license you want.
# No default value. Supports "@base".
license_url = "https://creativecommons.org/licenses/by-sa/4.0/deed"

# Replace "Your Name" with your name and "CC BY-SA 4.0" with the name of the license you want.
copyright = "&copy;&nbsp;$YEAR Your Name &vert; [CC BY-SA 4.0]($LICENSE_URL)"

# Not used yet.
# Supports "@base".
# privacy_policy_url = "@base/privacy-policy/"

# Not used yet.
# Supports "@base".
# terms_of_service_url = "@base/terms-of-service/"

# Not used yet.
# Supports "@base".
# search_page_url = "@base/search/"
```

The `copyright` variable supports Markdown and these variables:
`$BASE_URL`, `$YEAR` (uses `since`), and `$LICENSE_URL` (uses `license_url`).

### Language-specific options

The date format differs depending on whether `locale` is set.
If `locale` is not set, see [strftime specifiers](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html#conversion-specifications).
If `locale` is set, see [UTS-35 datetime patterns](https://unicode.org/reports/tr35/tr35-dates.html#Date_Field_Symbol_Table).

```toml ,name=zola.toml
# For English
[extra.languages.en]

# Locale for `date_format`.
# e.g. "en-US".
# No default value.
locale = "en"

# Change it to "%Y %b %-d" if `locale` is not set.
# Default value: "%F" (strftime) or "y MMM d" (UTS-35)
date_format = "y MMM d"

# To format numbers for a different locale. e.g. "en-GB".
# Useful if lang is not a valid locale.
# num_format = ""

# To set a different lang attribute for the document.
# Also changes the interface language. e.g. "en-GB".
# hreflang = ""

# Default value: extra.page_info
# page_info = []

# Default value: extra.page_info_on_paginator
# page_info_on_paginator = []

# Default value: extra.header_menu_name
# header_menu_name = "menu_name"

# Default value: extra.header_buttons
# header_buttons = []

# Set a description for taxonomy pages.
[extra.languages.en.taxonomy_descriptions]
categories = "A map of all categories on this site. Start exploring!"
tags = "A map of all tags on this site. Start exploring!"
authors = "A map of all authors on this site. Start exploring!"

# Set a description for term pages.
# "$NAME" will be automatically replaced.
[extra.languages.en.term_descriptions]
categories = "Browse articles related to $NAME. Start exploring!"
tags = "Browse articles related to $NAME. Start exploring!"
authors = "Browse articles written by $NAME. Start exploring!"
```

```toml ,name=zola.toml
# For French
[extra.languages.fr]
date_format = "%F"
num_format = "fr"
```

### Web analytics

#### GoatCounter

Set only if you use [GoatCounter](https://www.goatcounter.com/).

```toml ,name=zola.toml
[extra.goatcounter]
# No default value.
endpoint = "https://MYCODE.goatcounter.com/count"

# To enable tracking pixel, set to an empty string.
# If your "base_url" includes a subpath, set to
# the subpath without a trailing slash.
# noscript_prefix = ""
```

#### Vercel Analytics

Set only if you use [Vercel Web Analytics](https://vercel.com/docs/analytics).

```toml ,name=zola.toml
[extra.vercel_analytics]
# No default value.
src = "/_vercel/insights/script.js"
```

#### Prevent tracking your own pageviews

Open a page of your site, adding `#disable-analytics` to the page address.
Do this once for each browser and device.

### Comments

See [giscus.app](https://giscus.app/).
Only available when `extra.comment` in the front matter or `extra.comment` in the config is set to `true`.

```toml ,name=zola.toml
[extra.giscus]
# No default value.
repo = ""
# No default value.
repo_id = ""
# No default value.
category = ""
# No default value.
category_id = ""
# Default value: "pathname"
mapping = "pathname"
# Default value: 1
strict = 1
# Default value: 0
reactions_enabled = 0
# Default value: 0
emit_metadata = 0
# Default value: "top"
input_position = "top"
# Default value: "preferred_color_scheme"
theme = "preferred_color_scheme"
# Default value: "en"
lang = "en"
# Default value: "lazy"
loading = "lazy"
```

## Contributing

### Localization

Feel free to contribute new translations or improve existing ones.

To add a new language, create a file `LANG_CODE.json` in the `static/i18n` directory.
See [ISO 639-1](https://localizely.com/iso-639-1-list/) codes.

```sh
echo '{}' > static/i18n/LANG_CODE.json
node ./static/i18n/sync.js
```

A live preview is available in the following languages:

[Arabic](https://salif.github.io/linkita/ar/),
[Bulgarian](https://salif.github.io/linkita/bg/),
[Esperanto](https://salif.github.io/linkita/eo/),
[Spanish](https://salif.github.io/linkita/es/),
[Persian](https://salif.github.io/linkita/fa/),
[French](https://salif.github.io/linkita/fr/),
[Globasa](https://salif.github.io/linkita/gb/),
[Japanese](https://salif.github.io/linkita/ja/),
[Korean](https://salif.github.io/linkita/ko/),
[English](https://salif.github.io/linkita/),
[Turkish](https://salif.github.io/linkita/tr/),
[Chinese](https://salif.github.io/linkita/zh/).

## Sites using Linkita

- [Zola Themes Collection](https://github.com/salif/zola-themes-collection)
- [Salif's site](https://tangled.org/yen.salif.eu/personal-web-page)
- [Rratic's blog](https://github.com/Rratic/rratic.github.io)

If your blog is using Linkita and is open source, feel free to create a pull request to add it to this list.

## AI Disclosure

AI tools are used to translate the content into various languages in the `demo` branch and
very rarely for template logic in the `main` branch.

        