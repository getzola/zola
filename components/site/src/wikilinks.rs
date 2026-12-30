use ahash::AHashSet;
use content::Library;
use markdown::WikilinkResolver;

/// We take all pages/sections that will be rendered and build a resolver from those
pub fn build_wikilinks(library: &Library) -> WikilinkResolver {
    let mut resolver = WikilinkResolver::default();
    let mut assets = AHashSet::new();
    for p in library.pages.values().filter(|x| x.meta.render) {
        resolver.add(&p.file.relative, &p.meta.aliases);
        assets.extend(p.colocated_assets.keys().map(String::as_str));
    }
    for path in assets {
        resolver.add_asset(path);
    }
    resolver
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use config::Config;
    use content::{FrontMatter, Library, Page};
    use markdown::{WikilinkError, WikilinkTarget};

    fn page(path: &str, aliases: &[&str], render: bool) -> Page {
        let mut page =
            Page::new(Path::new(&format!("content/{path}")), FrontMatter::default(), Path::new(""));
        page.file.relative = path.to_string();
        page.meta.aliases = aliases.iter().map(|alias| alias.to_string()).collect();
        page.meta.render = render;
        page
    }

    fn with_asset(mut page: Page, path: &str, owner: &str) -> Page {
        let rel = path.rsplit_once('/').unwrap().1;
        page.colocated_assets.insert(path.to_string(), (owner.to_string(), rel.to_string()));
        page
    }

    #[test]
    fn includes_aliases_and_render_disabled_content() {
        let config = Config::default_for_test();
        let mut library = Library::new(&config);
        library.insert(page("guides/quickstart.md", &["/start/"], true));
        library.insert(with_asset(
            page("notes/private/index.md", &["/private-note/"], false),
            "notes/private/private.pdf",
            "notes/private/index.md",
        ));
        let section = with_asset(
            page("docs/_index.md", &["/documentation/"], true),
            "docs/source.pdf",
            "docs/_index.md",
        );
        assert!(section.is_section());
        library.insert(section);
        // Only the translation renders
        library.insert(with_asset(
            page("trip/index.md", &[], false),
            "trip/photo.jpg",
            "trip/index.md",
        ));
        library.insert(with_asset(
            page("trip/index.fr.md", &[], true),
            "trip/photo.jpg",
            "trip/index.md",
        ));

        let resolver = build_wikilinks(&library);
        assert_eq!(
            resolver.resolve("start"),
            Ok(&WikilinkTarget::Content("guides/quickstart.md".to_string()))
        );
        assert_eq!(resolver.resolve("notes/private"), Err(WikilinkError::Missing));
        assert_eq!(resolver.resolve("private-note"), Err(WikilinkError::Missing));
        assert_eq!(
            resolver.resolve("docs/_index"),
            Ok(&WikilinkTarget::Content("docs/_index.md".to_string()))
        );
        assert_eq!(
            resolver.resolve("documentation"),
            Ok(&WikilinkTarget::Content("docs/_index.md".to_string()))
        );
        assert_eq!(
            resolver.resolve("source.pdf"),
            Ok(&WikilinkTarget::Asset("docs/source.pdf".to_string()))
        );
        assert_eq!(resolver.resolve("private.pdf"), Err(WikilinkError::Missing));
        assert_eq!(
            resolver.resolve("photo.jpg"),
            Ok(&WikilinkTarget::Asset("trip/photo.jpg".to_string()))
        );
    }
}
