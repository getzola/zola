use std::path::Path;
use std::sync::Arc;

use giallo::{DataAttrPosition, HighlightOptions, Registry, ThemeVariant};
use serde::{Deserialize, Serialize};

use errors::{Context, Result, bail};
use utils::types::InsertAnchor;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum HighlightStyle {
    #[default]
    Inline,
    Class,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Highlighting {
    /// Emit an error for missing highlight languages. Defaults to false
    #[serde(default)]
    pub error_on_missing_language: bool,
    #[serde(default)]
    pub style: HighlightStyle,
    /// Single theme name. Mutually exclusive with light_theme/dark_theme.
    pub theme: Option<String>,
    /// Light theme for dual-theme mode.
    pub light_theme: Option<String>,
    /// Dark theme for dual-theme mode.
    pub dark_theme: Option<String>,
    /// If css output should set color-scheme when using a dual theme.
    /// Defaults to true.
    pub add_color_scheme: Option<bool>,
    #[serde(default)]
    pub extra_grammars: Vec<String>,
    #[serde(default)]
    pub extra_themes: Vec<String>,
    #[serde(default)]
    pub data_attr_position: DataAttrPosition,
    // We pass the whole config around for some Tera functions and this is big
    #[serde(skip, default)]
    pub registry: Arc<Registry>,
}

impl Highlighting {
    pub fn init(&mut self, root_dir: &Path) -> Result<()> {
        let mut registry = Registry::builtin()?;

        for grammar in &self.extra_grammars {
            let path = root_dir.join(grammar);
            registry.add_grammar_from_path(&path).with_context(|| {
                format!("Failed to load `extra_grammars` entry `{grammar}` at `{path:?}`.")
            })?;
        }

        for theme in &self.extra_themes {
            let path = root_dir.join(theme);
            registry.add_theme_from_path(&path).with_context(|| {
                format!("Failed to load `extra_themes` entry `{theme}` at `{path:?}`.")
            })?;
        }

        registry.link_grammars();

        match (&self.theme, &self.light_theme, &self.dark_theme) {
            (Some(theme), None, None) => {
                if !registry.contains_theme(theme) {
                    bail!("Theme `{theme}` does not exist");
                }
            }
            (None, Some(light_theme), Some(dark_theme)) => {
                if !registry.contains_theme(light_theme) {
                    bail!("Theme `{light_theme}` does not exist");
                }
                if !registry.contains_theme(dark_theme) {
                    bail!("Theme `{dark_theme}` does not exist");
                }
            }
            (None, None, None) => {
                bail!(
                    "No theme specified in [markdown.highlighting]. Set either `theme` or both `light_theme` and `dark_theme`"
                );
            }
            _ => {
                bail!(
                    "Invalid theme configuration: set either `theme` alone, or both `light_theme` and `dark_theme`"
                );
            }
        }

        self.registry = Arc::new(registry);

        Ok(())
    }

    pub fn uses_classes(&self) -> bool {
        self.style == HighlightStyle::Class
    }

    pub fn generate_themes_css(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();

        if self.style == HighlightStyle::Inline {
            return out;
        }

        if let Some(theme) = &self.theme {
            out.push((
                "giallo.css",
                self.registry.generate_css(theme, "z-").expect("theme to be present"),
            ));
        } else if let (Some(light_theme), Some(dark_theme)) = (&self.light_theme, &self.dark_theme)
        {
            let (light_css, dark_css) = self
                .registry
                .generate_dual_css(light_theme, dark_theme, "z-")
                .expect("themes to be present");
            out.push(("giallo-light.css", light_css));
            out.push(("giallo-dark.css", dark_css));
        }

        out
    }

    pub fn highlight_options<'a>(&'a self, lang: &'a str) -> HighlightOptions {
        let mut opt = if let Some(theme) = &self.theme {
            HighlightOptions::new(lang, ThemeVariant::Single(theme))
        } else {
            // Validated in init(): light_theme and dark_theme are both present
            let light = self.light_theme.as_deref().unwrap();
            let dark = self.dark_theme.as_deref().unwrap();
            HighlightOptions::new(lang, ThemeVariant::Dual { light, dark })
        };

        if !self.error_on_missing_language {
            opt = opt.fallback_to_plain(true);
        }

        opt
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Markdown {
    /// Syntax highlighting option
    pub highlighting: Option<Highlighting>,
    /// Whether to render emoji aliases (e.g.: :smile: => 😄) in the markdown files
    pub render_emoji: bool,
    /// CSS class to add to external links
    pub external_links_class: Option<String>,
    /// Whether external links are to be opened in a new tab
    /// If this is true, a `rel="noopener"` will always automatically be added for security reasons
    pub external_links_target_blank: bool,
    /// Whether to set rel="nofollow" for all external links
    pub external_links_no_follow: bool,
    /// Whether to set rel="noreferrer" for all external links
    pub external_links_no_referrer: bool,
    /// Whether to set rel="external" for all external links
    pub external_links_external: bool,
    /// Whether smart punctuation is enabled (changing quotes, dashes, dots etc in their typographic form)
    pub smart_punctuation: bool,
    /// Whether parsing of definition lists is enabled
    pub definition_list: bool,
    /// Whether footnotes are rendered at the bottom in the style of GitHub.
    pub bottom_footnotes: bool,
    /// Add loading="lazy" decoding="async" to img tags. When turned on, the alt text must be plain text. Defaults to false
    pub lazy_async_image: bool,
    /// Whether to insert a link for each header like the ones you can see in this site if you hover one
    /// The default template can be overridden by creating a `anchor-link.html` in the `templates` directory
    pub insert_anchor_links: InsertAnchor,
    /// Whether to enable GitHub-style alerts
    pub github_alerts: bool,
    /// Whether to enable Wikilinks style links, eg [[title]] like Obsidian
    pub wikilinks: bool,
}

impl Markdown {
    pub fn validate_external_links_class(&self) -> Result<()> {
        // Validate external link class doesn't contain quotes which would break HTML and aren't valid in CSS
        if let Some(class) = &self.external_links_class
            && (class.contains('"') || class.contains('\''))
        {
            bail!("External link class '{}' cannot contain quotes", class)
        }
        Ok(())
    }

    pub fn has_external_link_tweaks(&self) -> bool {
        self.external_links_target_blank
            || self.external_links_no_follow
            || self.external_links_no_referrer
            || self.external_links_external
            || self.external_links_class.is_some()
    }

    pub fn construct_external_link_tag(&self, url: &str, title: &str) -> String {
        let mut rel_opts = Vec::new();
        let mut target = "".to_owned();
        let title = if title.is_empty() { "".to_owned() } else { format!("title=\"{}\" ", title) };

        let class = self
            .external_links_class
            .as_ref()
            .map_or("".to_owned(), |c| format!("class=\"{}\" ", c));

        if self.external_links_target_blank {
            // Security risk otherwise
            rel_opts.push("noopener");
            target = "target=\"_blank\" ".to_owned();
        }
        if self.external_links_no_follow {
            rel_opts.push("nofollow");
        }
        if self.external_links_no_referrer {
            rel_opts.push("noreferrer");
        }
        if self.external_links_external {
            rel_opts.push("external");
        }
        let rel = if rel_opts.is_empty() {
            "".to_owned()
        } else {
            format!("rel=\"{}\" ", rel_opts.join(" "))
        };

        format!("<a {}{}{}{}href=\"{}\">", class, rel, target, title, url)
    }
}

impl Default for Markdown {
    fn default() -> Markdown {
        Markdown {
            highlighting: None,
            render_emoji: false,
            external_links_class: None,
            external_links_target_blank: false,
            external_links_no_follow: false,
            external_links_no_referrer: false,
            external_links_external: true,
            smart_punctuation: false,
            definition_list: false,
            bottom_footnotes: false,
            lazy_async_image: false,
            insert_anchor_links: InsertAnchor::None,
            github_alerts: false,
            wikilinks: false,
        }
    }
}
