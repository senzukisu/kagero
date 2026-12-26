//! `kagero://` links: the website hands ready-made palettes to Kagero.
//!
//! A link looks like `kagero://palette?name=Ember&colors=ff9d42-f06b35-1a1c2c`. Anyone
//! can write one, so it is only ever read as text: a name and colors, nothing else. It
//! never names a file, opens an address or starts anything.
//!
//! Windows starts a new `kagero.exe` for every link. If Kagero is already open, that
//! second process leaves the link in the `inbox` folder and ends; the open window picks
//! it up from there.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, SystemTime};

use crate::core::palette::{sanitize_name, Palette, MAX_PALETTE_COLORS};
use crate::core::Rgba;

pub const SCHEME: &str = "kagero";
/// Longest link Kagero reads (256 colors with alpha and a long name fit).
const MAX_LINK_BYTES: usize = 4096;
/// Links left in the inbox longer than this are dropped.
const MAX_AGE: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(400);
const INBOX: &str = "inbox";
const LOCK_FILE: &str = "running.lock";

/// Whether a command-line argument is a link rather than a file.
pub fn is_link(arg: &str) -> bool {
    arg.get(..SCHEME.len() + 1)
        .is_some_and(|s| s[..SCHEME.len()].eq_ignore_ascii_case(SCHEME) && s.ends_with(':'))
}

/// Reads a palette link.
pub fn parse(link: &str) -> Result<Palette, &'static str> {
    if !is_link(link) || link.len() > MAX_LINK_BYTES {
        return Err("not a Kagero link");
    }
    let rest = link[SCHEME.len() + 1..].trim_start_matches('/');
    let rest = rest.split('#').next().unwrap_or(rest);
    let (what, query) = rest.split_once('?').unwrap_or((rest, ""));
    if !what.trim_end_matches('/').eq_ignore_ascii_case("palette") {
        return Err("this version of Kagero doesn't know this kind of link");
    }
    let mut name = String::new();
    let mut colors = Vec::new();
    for part in query.split('&') {
        let (key, value) = part.split_once('=').unwrap_or((part, ""));
        let value = percent_decode(value).ok_or("the link is damaged")?;
        match key {
            "name" => name = value,
            "colors" => {
                for hex in value.split(['-', ',']).filter(|h| !h.is_empty()) {
                    if colors.len() >= MAX_PALETTE_COLORS {
                        return Err("the palette has too many colors");
                    }
                    colors.push(Rgba::from_hex(hex).ok_or("the link has an unreadable color")?);
                }
            }
            _ => {}
        }
    }
    if colors.is_empty() {
        return Err("the link has no colors");
    }
    Ok(Palette {
        name: sanitize_name(&name),
        colors,
    })
}

/// Decodes `%XX` and `+`. `None` if the text is not valid UTF-8 or an escape is broken.
fn percent_decode(text: &str) -> Option<String> {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        out.push(match b {
            b'%' => {
                let digit = |b: Option<u8>| char::from(b?).to_digit(16);
                (digit(bytes.next())? * 16 + digit(bytes.next())?) as u8
            }
            b'+' => b' ',
            other => other,
        });
    }
    String::from_utf8(out).ok()
}

/// Held by the Kagero window that receives links, for as long as it is open.
pub struct Receiving {
    _lock: std::fs::File,
    inbox: PathBuf,
}

/// Becomes the window that receives links. `None` if another one already does.
pub fn claim(data_dir: &Path) -> Option<Receiving> {
    std::fs::create_dir_all(data_dir).ok()?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(false);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Nobody else can open the file while it is held; Windows frees it with the process.
        options.share_mode(0);
    }
    let lock = options.open(data_dir.join(LOCK_FILE)).ok()?;
    Some(Receiving {
        _lock: lock,
        inbox: data_dir.join(INBOX),
    })
}

/// Leaves `link` for the window that is already open.
pub fn hand_over(data_dir: &Path, link: &str) -> std::io::Result<()> {
    let inbox = data_dir.join(INBOX);
    std::fs::create_dir_all(&inbox)?;
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    let name = format!("{}-{}", now.as_nanos(), std::process::id());
    // Renamed when complete, so a half-written link is never read.
    let partial = inbox.join(format!("{name}.part"));
    std::fs::write(&partial, link)?;
    std::fs::rename(&partial, inbox.join(format!("{name}.link")))
}

/// Takes the links out of the inbox, oldest first.
fn collect(inbox: &Path) -> Vec<String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(inbox)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "link" || e == "part"))
        .collect();
    files.sort();
    let mut links = Vec::new();
    for path in files {
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        let old = meta
            .modified()
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > MAX_AGE);
        let partial = path.extension().is_some_and(|e| e == "part");
        if partial && !old {
            continue;
        }
        let usable = !old && meta.is_file() && meta.len() <= MAX_LINK_BYTES as u64;
        let text = usable
            .then(|| std::fs::read_to_string(&path).ok())
            .flatten();
        if std::fs::remove_file(&path).is_ok() {
            links.extend(text);
        }
    }
    links
}

impl Receiving {
    /// Watches the inbox in the background. `wake` runs after a link was sent.
    pub fn watch(self, wake: impl Fn() + Send + 'static) -> Receiver<String> {
        let (send, receive): (Sender<String>, _) = std::sync::mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("kagero-links".into())
            .spawn(move || loop {
                for link in collect(&self.inbox) {
                    if send.send(link).is_err() {
                        return;
                    }
                    wake();
                }
                std::thread::sleep(POLL);
            });
        receive
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_links_are_read() {
        let p =
            parse("kagero://palette?name=Ember%20%D0%81&colors=ff9d42-F06B35,1a1c2c80").unwrap();
        assert_eq!(p.name, "Ember Ё");
        assert_eq!(
            p.colors,
            [
                Rgba::opaque(0xFF, 0x9D, 0x42),
                Rgba::opaque(0xF0, 0x6B, 0x35),
                Rgba::new(0x1A, 0x1C, 0x2C, 0x80)
            ]
        );
        // Browsers may add a slash or change the case of the scheme.
        for link in [
            "KAGERO://palette/?colors=000",
            "kagero:palette?colors=%23000000&later=1",
            "kagero://palette?colors=000000#top",
        ] {
            let p = parse(link).expect(link);
            assert_eq!((p.name.as_str(), p.colors.len()), ("Palette", 1), "{link}");
        }
        let many = vec!["112233"; 256].join("-");
        assert_eq!(
            parse(&format!("kagero://palette?colors={many}"))
                .unwrap()
                .colors
                .len(),
            256
        );
    }

    #[test]
    fn anything_else_is_refused() {
        let many = vec!["123"; 257].join("-");
        for link in [
            "",
            "kagero",
            "C:\\a.kgr",
            "https://palette?colors=000",
            "kagero://open?file=C:%5Ca.kgr",
            "kagero://palette",
            "kagero://palette?colors=",
            "kagero://palette?colors=red",
            "kagero://palette?colors=12345",
            "kagero://palette?name=%&colors=000",
            "kagero://palette?name=%ff&colors=000",
            "ы",
            &format!("kagero://palette?colors={many}"),
            &format!("kagero://palette?colors=000&name={}", "a".repeat(5000)),
        ] {
            assert!(parse(link).is_err(), "{link:.60}");
        }
        // Text can't smuggle in line breaks or change its own direction on screen.
        let p = parse("kagero://palette?name=a%0Ab%E2%80%AEc&colors=000").unwrap();
        assert_eq!(p.name, "abc");
    }

    #[test]
    fn a_second_kagero_hands_the_link_over() {
        let dir = std::env::temp_dir().join(format!("kagero-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = claim(&dir).expect("first window");
        #[cfg(windows)]
        assert!(claim(&dir).is_none(), "only one window receives links");
        hand_over(&dir, "kagero://palette?colors=000").unwrap();
        hand_over(&dir, "kagero://palette?colors=fff").unwrap();
        std::fs::write(first.inbox.join("0.link"), vec![b'a'; 9000]).unwrap();
        std::fs::write(first.inbox.join("notes.txt"), "kept").unwrap();
        assert_eq!(
            collect(&first.inbox),
            ["kagero://palette?colors=000", "kagero://palette?colors=fff"]
        );
        assert!(collect(&first.inbox).is_empty());
        assert!(first.inbox.join("notes.txt").exists());
        drop(first);
        assert!(claim(&dir).is_some(), "free again after the window closed");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
