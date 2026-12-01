mod config;
mod theme;

pub use crate::config::{
    Config,
    languages::LanguageOptions,
    link_checker::LinkChecker,
    link_checker::LinkCheckerLevel,
    markup::{HighlightStyle, Highlighting, Markdown},
    search::{IndexFormat, Search},
    slugify::Slugify,
    taxonomies::TaxonomyConfig,
};
pub use giallo::Registry;
