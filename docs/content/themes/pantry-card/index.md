
+++
title = "pantry-card"
description = "A recipe theme with a servings scaler, Nutrition Facts panel, Recipe structured data and a clean one-page print view"
template = "theme.html"
date = 2026-12-17T08:50:07-08:00

[taxonomies]
theme-tags = []

[extra]
created = 2026-12-17T08:50:07-08:00
updated = 2026-12-17T08:50:07-08:00
repository = "https://github.com/biomixa/pantry-card.git"
homepage = "https://github.com/biomixa/pantry-card"
minimum_version = "0.23.0"
license = "MIT"
demo = ""

[extra.author]
name = "BIOMIXA"
homepage = "https://biomixa.com"
+++        

# Pantry Card

A [Zola](https://www.getzola.org) theme for recipe sites. Weights come first, servings scale in the browser, and each
recipe prints on one page.

![Pantry Card recipe page](screenshot.png)

## What it does

- **Servings scaler.** Plus and minus buttons change every amount. Grams stay decimal, cups and spoons turn into
  fractions. Without JavaScript the original amounts are shown.
- **Nutrition Facts panel.** You type unrounded values in the front matter. The theme rounds them the way US food labels
  do ([21 CFR 101.9](https://www.ecfr.gov/current/title-21/chapter-I/subchapter-B/part-101/subpart-A/section-101.9))
  and works out the % Daily Value for a 2,000 calorie diet.
- **Recipe structured data** (`schema.org/Recipe`, JSON-LD) from the same front matter.
- **Print view** without menu, buttons or tags.
- Light and dark colors, system fonts, keyboard focus styles, no requests to other servers. CSS and JS together are
  under 10 KB.

Needs Zola 0.23 or newer.

## Install

```bash
cd your-site
git submodule add https://github.com/biomixa/pantry-card themes/pantry-card
```

In your `config.toml`:

```toml
theme = "pantry-card"
compile_sass = true
taxonomies = [{ name = "tags" }]

[extra]
menu = [{ name = "Recipes", url = "@/recipes/_index.md" }]
footer = "Any Markdown text."
show_credit = true
```

Create `content/recipes/_index.md`. The home page lists this section, so the file must exist:

```toml
+++
title = "Recipes"
sort_by = "date"
paginate_by = 12
page_template = "recipe.html"
+++
```

## Write a recipe

```toml
+++
title = "Seeded oat crackers"
description = "Crisp crackers from rolled oats and seeds."
date = 2026-12-10

[taxonomies]
tags = ["baking"]

[extra]
servings = 8
prep_minutes = 15
cook_minutes = 45
total_minutes = 60
ingredients = [
  { qty = 160, unit = "g", name = "rolled oats", note = "about 1 3/4 cups" },
  { qty = 0.75, unit = "tsp", name = "fine salt" },
  { name = "pepper, to taste" },
]
steps = ["Plain-text steps for the structured data."]

[extra.nutrition]
serving = "4 crackers (45g)"
calories = 240
fat = 16.3
sodium = 222
carbs = 18.2
protein = 7.9
+++

1. The method goes here as normal Markdown.
```

| Key in `[extra]` | Meaning |
| --- | --- |
| `servings` | Number the amounts are written for. Turns the scaler on. |
| `yield` | Free text, for example `"2 jars"`. |
| `prep_minutes`, `cook_minutes`, `total_minutes` | Whole minutes. |
| `ingredients` | List of `{ qty, unit, name, note }`. Only `name` is required. |
| `steps`, `image`, `author` | Used in the structured data only. |
| `nutrition` | Values for **one serving**: `calories`, `fat`, `saturated_fat`, `trans_fat`, `cholesterol`, `sodium`, `carbs`, `fiber`, `sugars`, `added_sugars`, `protein`. Leave out what you do not know. |

The panel is meant for home cooks and bloggers. It is not a compliance tool for packaged food.

## License

MIT. Made by BIOMIXA in Irvine, California.

        