use ahash::AHashMap;

#[derive(Debug, PartialEq, Eq)]
pub enum WikilinkError {
    Missing,
    Ambiguous { candidates: Vec<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WikilinkTarget {
    Content(String),
    Asset(String),
}

impl WikilinkTarget {
    fn identity(&self) -> &str {
        match self {
            Self::Content(path) => identity(path),
            Self::Asset(path) => path,
        }
    }
}

/// Resolves content wikilinks by source path, output alias, or bare stem, and asset wikilinks by
/// path or bare filename.
///
/// Content targets are indexed by three forms that point back to the full source path:
///
/// 1. The source path without its `.md` extension, such as `docs/overview`.
/// 2. Each existing Zola alias, with surrounding slashes removed, such as `overview-old`.
/// 3. The bare stem, such as `overview`, when it differs from the full source path.
///
/// `blog/post/index.md` and `blog/_index.md` are also indexed by their folder path (`blog/post`,
/// `blog`), and their bare stem is the folder name.
///
/// Assets are indexed by their exact content-root-relative path and bare filename. A short name
/// that is identical to the full path is not indexed twice. Collisions are retained so resolution
/// can suggest qualified keys instead of choosing one arbitrarily. Exact paths take precedence over
/// aliases, and aliases take precedence over short names.
#[derive(Clone, Debug, Default)]
pub struct WikilinkResolver {
    targets: Vec<WikilinkTarget>,
    paths: AHashMap<String, Vec<usize>>,
    aliases: AHashMap<String, Vec<usize>>,
    names: AHashMap<String, Vec<usize>>,
}

fn identity(value: &str) -> &str {
    value.strip_suffix(".md").unwrap_or(value)
}

fn normalize_lookup(value: &str) -> Option<&str> {
    let normalized = value.trim_matches('/');
    (!normalized.is_empty()).then_some(normalized)
}

impl WikilinkResolver {
    pub fn add(&mut self, source_path: &str, aliases: &[String]) {
        self.insert(WikilinkTarget::Content(source_path.to_string()), aliases);
    }

    pub fn add_asset(&mut self, path: &str) {
        let Some(path) = normalize_lookup(path) else {
            return;
        };
        self.insert(WikilinkTarget::Asset(path.to_string()), &[]);
    }

    fn insert(&mut self, target: WikilinkTarget, aliases: &[String]) {
        let index = self.targets.len();
        let id = target.identity();
        let path = match target {
            WikilinkTarget::Content(_) => {
                id.strip_suffix("/index").or_else(|| id.strip_suffix("/_index")).unwrap_or(id)
            }
            WikilinkTarget::Asset(_) => id,
        };

        self.paths.entry(id.to_string()).or_default().push(index);
        if path != id {
            self.paths.entry(path.to_string()).or_default().push(index);
        }
        if let Some((_, name)) = path.rsplit_once('/') {
            self.names.entry(name.to_string()).or_default().push(index);
        }

        if matches!(target, WikilinkTarget::Content(_)) {
            for alias in aliases {
                if let Some(s) = normalize_lookup(alias) {
                    let candidates = self.aliases.entry(s.to_string()).or_default();
                    if !candidates.contains(&index) {
                        candidates.push(index);
                    }
                }
            }
        }
        self.targets.push(target);
    }

    fn select(&self, candidates: &[usize]) -> Result<&WikilinkTarget, WikilinkError> {
        if let [index] = candidates {
            return Ok(&self.targets[*index]);
        }

        let mut paths =
            candidates.iter().map(|index| self.targets[*index].identity()).collect::<Vec<_>>();
        paths.sort_unstable();
        paths.dedup();

        match paths.as_slice() {
            [_] => Ok(&self.targets[candidates[0]]),
            // We can't have missing here since we are only called if we have candidates
            _ => Err(WikilinkError::Ambiguous {
                candidates: paths.into_iter().map(str::to_string).collect(),
            }),
        }
    }

    pub fn resolve(&self, target: &str) -> Result<&WikilinkTarget, WikilinkError> {
        let Some(normalized) = normalize_lookup(target) else {
            return Err(WikilinkError::Missing);
        };

        if let Some(candidates) = self.paths.get(normalized) {
            return self.select(candidates);
        }
        if let Some(candidates) = self.aliases.get(normalized) {
            return self.select(candidates);
        }
        if !normalized.contains('/')
            && let Some(candidates) = self.names.get(normalized)
        {
            return self.select(candidates);
        }

        Err(WikilinkError::Missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Expected = Result<WikilinkTarget, WikilinkError>;

    fn content(path: &str) -> Expected {
        Ok(WikilinkTarget::Content(path.to_string()))
    }

    fn asset(path: &str) -> Expected {
        Ok(WikilinkTarget::Asset(path.to_string()))
    }

    fn ambiguous(candidates: &[&str]) -> Expected {
        Err(WikilinkError::Ambiguous {
            candidates: candidates.iter().map(|c| c.to_string()).collect(),
        })
    }

    #[test]
    fn resolves_wikilinks() {
        let mut resolver = WikilinkResolver::default();
        for (path, aliases) in [
            ("about.md", &[][..]),
            ("_index.md", &[]),
            ("blog/_index.md", &[]),
            ("blog/overview.md", &[]),
            ("docs/overview.md", &[]),
            ("blog/my-post/index.md", &[]),
            ("blog/other-post/index.md", &[]),
            ("notes/clash.md", &[]),
            ("notes/clash/index.md", &[]),
            ("guides/quickstart.md", &["/start/".to_string()]),
            ("archive/manual.pdf.md", &[]),
        ] {
            resolver.add(path, aliases);
        }
        resolver.add_asset("guides/source.pdf");
        resolver.add_asset("guides/manual.pdf");

        let tests = [
            ("about", content("about.md")),
            ("_index", content("_index.md")),
            ("blog/_index", content("blog/_index.md")),
            ("blog/overview", content("blog/overview.md")),
            ("blog/my-post/index", content("blog/my-post/index.md")),
            ("archive/manual.pdf", content("archive/manual.pdf.md")),
            ("quickstart", content("guides/quickstart.md")),
            ("start", content("guides/quickstart.md")),
            ("blog", content("blog/_index.md")),
            ("blog/my-post", content("blog/my-post/index.md")),
            ("my-post", content("blog/my-post/index.md")),
            ("guides/source.pdf", asset("guides/source.pdf")),
            ("source.pdf", asset("guides/source.pdf")),
            ("guides/manual.pdf", asset("guides/manual.pdf")),
            ("about.md", Err(WikilinkError::Missing)),
            ("index", Err(WikilinkError::Missing)),
            ("manual", Err(WikilinkError::Missing)),
            ("overview", ambiguous(&["blog/overview", "docs/overview"])),
            ("manual.pdf", ambiguous(&["archive/manual.pdf", "guides/manual.pdf"])),
            ("notes/clash", ambiguous(&["notes/clash", "notes/clash/index"])),
            ("clash", ambiguous(&["notes/clash", "notes/clash/index"])),
        ];
        for (input, expected) in tests {
            assert_eq!(resolver.resolve(input).cloned(), expected, "{input}");
        }
    }
}
