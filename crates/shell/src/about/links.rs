use gpui_kit::App;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The address of Impulse's author: ASCEND is built on their project, and ABOUT says so.
pub const EMAIL: &str = "contact@kitbyte.dev";

/// Impulse, the open-source project ASCEND is built on, named once: its page and the issues its changelog cites.
macro_rules! upstream {
    () => {
        "tweak-for-me/impulse"
    };
}

const UPSTREAM: &str = concat!("https://github.com/", upstream!());

/// ASCEND's own repository, `owner/name`, given when a release is built (`ASCEND_REPO`): its releases feed the
/// updates and its issues take bug reports. A build without it looks for no update and offers no bug report: neither
/// may fall back to Impulse's, whose releases are not ASCEND and whose issues are not ASCEND's.
const OWN: Option<&str> = option_env!("ASCEND_REPO");

/// ASCEND's repository when the build names a well-formed one.
fn own() -> Option<&'static str> {
    OWN.map(str::trim).filter(|slug| slug_shaped(slug))
}

/// `owner/name`, each part GitHub's characters only: the value ends up in addresses.
fn slug_shaped(slug: &str) -> bool {
    let part = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
    slug.split_once('/').is_some_and(|(owner, name)| part(owner) && part(name) && !name.contains('/'))
}

/// The release list `updater` reads, when this build has one; a host with the same JSON shape (Gitea, Forgejo) can take
/// its place through the settings' own feed.
pub fn feed() -> Option<String> {
    own().map(|slug| format!("https://api.github.com/repos/{slug}/releases?per_page=30"))
}

/// An issue or a pull request of Impulse, as its changelog cites them: GitHub sends an issue's address on to a pull
/// request's.
pub fn issue(number: &str) -> String {
    format!("{UPSTREAM}/issues/{number}")
}

pub fn profile(login: &str) -> String {
    format!("https://github.com/{login}")
}

/// Every address the app sends the user to; the one place to change when one moves.
#[derive(Clone, Copy)]
pub enum Link {
    /// Impulse's repository: the project ASCEND is built on, its code and its license.
    Repo,
    Discord,
    /// ASCEND's own issue form; only in a build that names ASCEND's repository.
    Bug,
    Support,
    Email,
}

impl Link {
    /// Whether the link leads anywhere in this build: a bug report needs ASCEND's own repository.
    pub fn offered(self) -> bool {
        self.url().is_some()
    }

    pub fn open(self, cx: &mut App) {
        if let Some(url) = self.url() {
            cx.open_url(&url);
        }
    }

    fn url(self) -> Option<String> {
        Some(match self {
            Link::Repo => UPSTREAM.into(),
            Link::Discord => "https://discord.gg/kVZX6EBWwx".into(),
            // The issue form's `version` field arrives filled in: the first thing a fix needs.
            Link::Bug => format!("https://github.com/{}/issues/new?template=bug_report.yml&version={VERSION}", own()?),
            Link::Support => "https://buymeacoffee.com/kitbyte".into(),
            Link::Email => format!("mailto:{EMAIL}?subject=ASCEND%20{VERSION}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bug_report_goes_to_ascend_with_the_version_or_nowhere() {
        match own() {
            Some(slug) => {
                assert_eq!(Link::Bug.url(), Some(format!("https://github.com/{slug}/issues/new?template=bug_report.yml&version={VERSION}")))
            }
            None => assert!(Link::Bug.url().is_none() && !Link::Bug.offered() && feed().is_none()),
        }
    }

    #[test]
    fn a_link_is_a_web_page_or_a_mail_address() {
        for link in [Link::Repo, Link::Discord, Link::Bug, Link::Support, Link::Email] {
            let Some(url) = link.url() else { continue };
            assert!(url.starts_with("https://") || url.starts_with(&format!("mailto:{EMAIL}")), "{url}");
            assert!(!url.contains(' '), "{url}");
        }
    }

    #[test]
    fn only_an_owner_and_a_name_make_a_repository() {
        assert!(slug_shaped("ascend-suite/ascend") && slug_shaped("a.b/c_d-1"));
        for bad in ["", "ascend", "/ascend", "ascend/", "a/b/c", "a b/c", "a/b?x=1", "https://github.com/a/b"] {
            assert!(!slug_shaped(bad), "{bad}");
        }
    }
}
