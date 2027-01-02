//! New versions: what GitHub says about the newest one, and what is remembered from one run to the next.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// Where releases come from.
pub const REPO: &str = "w5731/smooth";
/// The file of a release that is the program, for this processor. Older copies know the first name only.
const FILE: &str = if cfg!(target_arch = "aarch64") { "smooth-arm64.exe" } else { "smooth.exe" };
/// Nothing this program has a reason to be bigger than.
pub const LARGEST: u64 = 64 << 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32, pub u16);
impl Version {
    /// The upstream version sorts first. Older update histories have no fork revision.
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim();
        let s = s.strip_prefix('v').unwrap_or(s);
        let (upstream, revision) = match s.split_once("-fork.") {
            Some((base, revision)) => (base, revision.parse::<u16>().ok().filter(|n| *n > 0 && n.to_string() == revision)?),
            None => (s, 0),
        };
        let mut n = upstream.split('.').map(|p| p.parse::<u32>().ok().filter(|_| p.bytes().all(|b| b.is_ascii_digit())));
        let v = Version(n.next()??, n.next()??, n.next()??, revision);
        n.next().is_none().then_some(v)
    }
    /// The one that is running.
    pub fn own() -> Version {
        let mut v = Version::parse(env!("CARGO_PKG_VERSION")).expect("stable upstream version");
        v.3 = include!("../../../FORK_VERSION");
        v
    }
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)?;
        if self.3 > 0 {
            write!(f, "-fork.{}", self.3)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Head(String),
    Item(String),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: Version,
    pub notes: Vec<Note>,
    /// Where the program can be fetched.
    pub url: String,
    pub size: u64,
    /// SHA-256 in small hexadecimal letters.
    pub sum: String,
    pub page: String,
}

/// The answer of `/repos/…/releases/latest`. A release that lacks anything needed to check the file is none.
pub fn read(json: &str) -> Option<Release> {
    let v: Value = serde_json::from_str(json).ok()?;
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if ["draft", "prerelease"].iter().any(|k| v.get(k).and_then(Value::as_bool).unwrap_or(false)) {
        return None;
    }
    let file = v.get("assets")?.as_array()?.iter().find(|a| text(a, "name") == FILE)?;
    let digest = text(file, "digest").to_lowercase();
    let r = Release {
        version: Version::parse(&text(&v, "tag_name")).filter(|v| v.3 > 0)?,
        notes: notes(&text(&v, "body")),
        url: text(file, "browser_download_url"),
        size: file.get("size")?.as_u64()?,
        sum: digest.strip_prefix("sha256:")?.into(),
        page: text(&v, "html_url"),
    };
    let ours = r.url.starts_with(&format!("https://github.com/{REPO}/releases/download/")) && r.page.starts_with(&format!("https://github.com/{REPO}/releases/"));
    let whole = r.sum.len() == 64 && r.sum.bytes().all(|b| b.is_ascii_hexdigit()) && (1..=LARGEST).contains(&r.size);
    (ours && whole).then_some(r)
}

/// The Markdown of a release as plain lines.
fn notes(md: &str) -> Vec<Note> {
    let mut v: Vec<Note> = vec![];
    // Whether the next line still belongs to the last one.
    let mut on = false;
    for l in md.lines().map(str::trim) {
        if l.is_empty() || l.starts_with("<!--") {
            on = false;
        } else if l.starts_with('#') {
            v.push(Note::Head(plain(l.trim_start_matches('#'))));
            on = false;
        } else if let Some(t) = l.strip_prefix("- ").or(l.strip_prefix("* ")) {
            v.push(Note::Item(plain(t)));
            on = true;
        } else if let (true, Some(Note::Item(t) | Note::Text(t))) = (on, v.last_mut()) {
            *t = format!("{t} {}", plain(l));
        } else {
            v.push(Note::Text(plain(l)));
            on = true;
        }
    }
    v.retain(|n| !matches!(n, Note::Head(t) | Note::Item(t) | Note::Text(t) if t.is_empty()));
    v.truncate(60);
    v
}
/// Without the signs that make words bold, and with links reduced to their words.
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('[') {
        let Some(b) = rest[a + 1..].find("](").map(|b| a + 1 + b) else { break };
        if let Some(inner) = rest[a + 1..b].rfind('[') {
            out += &rest[..a + 1 + inner];
            rest = &rest[a + 1 + inner..];
            continue;
        }
        let Some(c) = rest[b + 2..].find(')').map(|c| b + 2 + c) else { break };
        out += &rest[..a];
        out += &rest[a + 1..b];
        rest = &rest[c + 1..];
    }
    out += rest;
    out.replace("**", "").replace('`', "").trim().chars().take(400).collect()
}

/// Kept in `update.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// The version that ran last.
    pub ran: String,
    /// The newest one the user was told about.
    pub told: String,
    /// One that did not start and was taken back.
    pub failed: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Updated,
    Failed(String),
}
impl Memory {
    /// Called once at every start: is there something to say about the version now running?
    pub fn begin(&mut self, own: Version) -> Option<News> {
        let was = Version::parse(&std::mem::replace(&mut self.ran, own.to_string()));
        match std::mem::take(&mut self.failed) {
            f if !f.is_empty() => Some(News::Failed(f)),
            _ => was.filter(|w| *w < own).map(|_| News::Updated),
        }
    }
    /// Whether this version is still news. It is only once.
    pub fn tell(&mut self, v: Version) -> bool {
        // On first switching to this fork, the last notification may be for a newer upstream build.
        let new = Version::parse(&self.told).is_none_or(|t| t < v || t.3 == 0 && v.3 != 0);
        if new {
            self.told = v.to_string();
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(change: impl Fn(&mut Value)) -> Option<Release> {
        let mut v = serde_json::json!({
            "tag_name": "v0.3.0-fork.1", "draft": false, "prerelease": false, "html_url": "https://github.com/w5731/smooth/releases/tag/v0.3.0-fork.1",
            "body": "## New\r\n\r\n- **Updates** from the [program](https://x.y/z) itself,\r\n  with `notes`\r\n* Second\r\n\r\nThanks!\r\n",
            "assets": [{
                "name": FILE, "size": 3000000, "digest": "sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
                "url": "https://api.github.com/repos/w5731/smooth/releases/assets/1",
                "browser_download_url": format!("https://github.com/w5731/smooth/releases/download/v0.3.0-fork.1/{FILE}"),
            }],
        });
        change(&mut v);
        read(&v.to_string())
    }

    /// The program for the other kind of processor.
    const OTHER: &str = if cfg!(target_arch = "aarch64") { "smooth.exe" } else { "smooth-arm64.exe" };

    #[test]
    fn versions() {
        let v = |s| Version::parse(s);
        assert_eq!(v("v0.2.10"), Some(Version(0, 2, 10, 0)));
        assert!(v("0.2.10") > v("0.2.9") && v("1.0.0") > v("0.99.99"));
        for bad in ["", "v", "1.2", "1.2.3.4", "0.3.0-beta", "1.+2.3", "1.2.99999999999"] {
            assert_eq!(v(bad), None, "{bad}");
        }
        assert_eq!(Version::own().to_string(), format!("{}-fork.{}", env!("CARGO_PKG_VERSION"), include_str!("../../../FORK_VERSION").trim()));
    }
    #[test]
    fn fork_revisions_are_numeric_and_follow_the_upstream_version() {
        let v = |s| Version::parse(s).unwrap();
        assert!(v("0.7.1") < v("0.7.1-fork.1"));
        assert!(v("v0.7.1-fork.9") < v("0.7.1-fork.10"));
        assert!(v("0.7.1-fork.10") < v("0.7.2-fork.1"));
        assert_eq!(Version::parse(&Version::own().to_string()), Some(Version::own()));
        for bad in ["0.7.1-fork.0", "0.7.1-fork.01", "0.7.1-fork.+2", "0.7.1-fork.65536", "0.7.1-fork.1-beta"] {
            assert_eq!(Version::parse(bad), None);
        }
    }
    #[test]
    fn a_release() {
        let r = answer(|_| {}).unwrap();
        assert_eq!((r.version, r.size), (Version(0, 3, 0, 1), 3_000_000));
        assert!(r.sum.starts_with("ba7816bf"));
        assert_eq!(r.notes, [Note::Head("New".into()), Note::Item("Updates from the program itself, with notes".into()), Note::Item("Second".into()), Note::Text("Thanks!".into())]);
    }
    #[test]
    fn each_processor_gets_its_own_file() {
        let r = answer(|v| {
            let mut other = v["assets"][0].clone();
            (other["name"], other["size"]) = (OTHER.into(), 1.into());
            v["assets"].as_array_mut().unwrap().insert(0, other);
        });
        assert_eq!(r.unwrap().size, 3_000_000);
    }
    /// Whatever cannot be checked, or comes from somewhere else, is not offered.
    #[test]
    fn not_a_release() {
        assert_eq!(answer(|v| v["tag_name"] = "v0.7.2".into()), None);
        assert_eq!(answer(|v| v["prerelease"] = true.into()), None);
        assert_eq!(answer(|v| v["assets"][0]["name"] = OTHER.into()), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = Value::Null), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = "sha256:12".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["size"] = (1u64 << 40).into()), None);
        assert_eq!(answer(|v| v["html_url"] = "https://github.com/fursonek/smooth/releases/tag/v0.3.0".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "https://github.com/fursonek/smooth/releases/download/v0.3.0-fork.1/smooth.exe".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "http://github.com/w5731/smooth/releases/download/v0.3.0-fork.1/smooth.exe".into()), None);
        assert_eq!(read(r#"{"message": "Not Found"}"#), None);
    }
    #[test]
    fn upstream_notifications_do_not_hide_the_first_fork_update() {
        let mut memory = Memory { told: "0.8.0".into(), ..Default::default() };
        let update = Version(0, 7, 1, 2);
        assert!(memory.tell(update));
        assert!(!memory.tell(update));
        assert!(!memory.tell(Version(0, 7, 1, 1)));
    }
    #[test]
    fn told_once() {
        let mut m = Memory::default();
        assert!(m.tell(Version(0, 3, 0, 0)) && !m.tell(Version(0, 3, 0, 0)) && !m.tell(Version(0, 2, 9, 0)) && m.tell(Version(0, 3, 1, 0)));
    }
    #[test]
    fn after_an_update() {
        let mut m = Memory::default();
        // The very first start is no update.
        assert_eq!(m.begin(Version(0, 2, 0, 0)), None);
        assert_eq!(m.begin(Version(0, 3, 0, 0)), Some(News::Updated));
        assert_eq!(m.begin(Version(0, 3, 0, 0)), None);
        // Back to an old one by hand.
        assert_eq!(m.begin(Version(0, 2, 0, 0)), None);
        m.failed = "0.3.1".into();
        assert_eq!(m.begin(Version(0, 2, 0, 0)), Some(News::Failed("0.3.1".into())));
        assert_eq!(m.begin(Version(0, 2, 0, 0)), None);
    }
    #[test]
    fn bracketed_text_before_a_link_is_kept() {
        assert_eq!(plain("[fix] see [notes](https://example.com)"), "[fix] see notes");
        assert_eq!(plain("[unclosed [link](https://example.com)"), "[unclosed link");
        assert_eq!(plain("[](https://example.com)"), "");
    }
}
