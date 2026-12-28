
+++
title = "Contrast"
description = "A minimal blog theme with dark mode, full-text search and local KaTeX."
template = "theme.html"
date = 2026-12-16T17:08:34+01:00

[taxonomies]
theme-tags = ['blog', 'minimal', 'dark-mode', 'search', 'katex']

[extra]
created = 2026-12-16T17:08:34+01:00
updated = 2026-12-16T17:08:34+01:00
repository = "https://github.com/niklasbuschmann/contrast-zola.git"
homepage = "https://github.com/niklasbuschmann/contrast-zola"
minimum_version = "0.23.0"
license = "Unlicense"
demo = ""

[extra.author]
name = "Niklas Buschmann"
homepage = "https://niklasbuschmann.github.io/"
+++        

# Contrast for Zola

A minimal blog theme ported from [Contrast for Jekyll](https://github.com/niklasbuschmann/contrast). Requires [Zola](https://www.getzola.org/documentation/getting-started/installation/) 0.23.0 or later. The demo loads its stylesheets, fonts, scripts, icons and images locally.

## Run the demo

From the repository root, run `zola serve` and open [localhost:1111](http://127.0.0.1:1111/). To use the demo as your blog, edit [zola.toml](zola.toml), replace the sample posts in [content](content/) and run `zola build`. Deploy the contents of `public/`.

## Install as a theme

For a separate site, place this directory at `themes/contrast-zola/` inside your Zola project. For a Git submodule, use the URL where you host the theme. The example below assumes the repository has been published at `niklasbuschmann/contrast-zola`.

```sh
git submodule add https://github.com/niklasbuschmann/contrast-zola.git themes/contrast-zola
```

Set these options in your site's `zola.toml`. Use your public URL, including any subdirectory.

```toml
base_url = "https://example.org/blog"
theme = "contrast-zola"
title = "My blog"
author = "Blog Author"
description = "Notes and articles."
generate_feeds = true
feed_filenames = ["atom.xml", "rss.xml", "search.json"]

[markdown.highlighting]
theme = "github-dark"

[extra]
external = [{ title = "Subscribe", icon = "rss", url = "/atom.xml" }]
```

Add `content/_index.md` and choose the order of your posts. Uncomment `paginate_by` to split the home page into groups of ten.

```toml
+++
sort_by = "date"
# paginate_by = 10
+++
```

Write a post in `content/2026-01-01-hello.md`. Zola reads the date from the filename. A directory such as `content/2026-01-01-hello/index.md` also works and lets you keep images beside the Markdown.

```markdown
+++
title = "Hello"
description = "My first post."
+++

This paragraph appears on the home page.

<!-- more -->

The rest of the article starts here.
```

Run `zola serve`. To update a submodule installation later, run `git submodule update --remote themes/contrast-zola` and commit the updated submodule reference.

## Layout and menus

The layouts use the native CSS from [contrast-hugo](https://github.com/niklasbuschmann/contrast-hugo/tree/18e38fa4051c58e806dcfab73f8d1230411b5408/static/css). The full-width layout uses [index.css](static/css/index.css) directly. Both `frame.css` and `minimal.css` import it. Zola supplies syntax colors inline. The `pre` rule sets the code background and spaces optional line numbers.

The home page shows excerpts by default. Without a `<!-- more -->` marker, it uses the description or a short text preview. Set these options under `[extra]` in `zola.toml`.

| Option | Default | Effect |
| --- | --- | --- |
| `excerpts` | `true` | Set to `false` for a compact archive on the home page. |
| `show_frame` | `true` | Add a frame on wide screens. |
| `show_minimal` | `false` | Use the minimal header and footer. Takes precedence over `show_frame`. |
| `date_format` | `"%B %d, %Y"` | Format dates in posts and archives. |
| `math` | `false` | Load KaTeX across the site. |

Zola skips undated pages in sections sorted by date. Use a separate section for each undated page. Copy [content/about](content/about/) and [content/archive](content/archive/) into your site's `content/` directory for the example pages. The archive lists all posts from the root section, including posts on later pages.

```toml
[extra]
navigation = [
  { title = "Archive", url = "/archive/" },
  { title = "About", url = "/about/" },
]
external = [
  { title = "GitHub", icon = "github", url = "https://github.com/" },
  { title = "Subscribe", icon = "rss", url = "/atom.xml" },
]
```

Local menu paths beginning with `/` are relative to `base_url`. Use an [Akar icon name](https://icon-sets.iconify.design/akar-icons/) or omit `icon` for a text link. Only selected icons are embedded in the HTML. A `footer` array with the same format replaces previous and next post links.

For an illustrated heading, set `hero = "assets/about.svg"` or `hero = "assets/library.svg"` in a page’s `[extra]` table. You can also use your own image relative to `static/`.

## Search and feeds

Zola builds full-text Atom and RSS feeds and a search index from the same dated posts. The `feed_limit` and `include_in_feeds` settings apply to all three outputs. Remove `"search.json"` from `feed_filenames` to hide the search button.

The color toggle and search use [the same script as contrast-hugo](https://github.com/niklasbuschmann/contrast-hugo/blob/18e38fa4051c58e806dcfab73f8d1230411b5408/static/utils.js). Search loads the index on first use and matches titles, text, tags and categories. The template keeps the index for the current page so sites sharing a domain can use separate indexes.

To use tags or categories, add `taxonomies = [{ name = "tags" }, { name = "categories" }]` at the top level of `zola.toml`. See the [example post](content/2017-02-01-markdown-examples/index.md) for the front matter.

## Math

For one post, set `math = true` under `[extra]` in its front matter. Write `$$x^2$$` for display math and `\\(x^2\\)` for inline math in Markdown. KaTeX renders equations in the browser.

## License

[Unlicense](LICENSE.txt). The bundled [PT Sans](static/assets/PT-Sans/License.txt), [Akar Icons](static/assets/Akar-LICENSE.txt) and [KaTeX](static/assets/katex/LICENSE.txt) retain their own licenses. 
        