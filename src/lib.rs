//! Platform-independent browser state. Only the trusted local shell sends commands.
pub mod manifest;
pub mod protection;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;
use url::Url;

pub const SHELL: &str = include_str!(concat!(env!("OUT_DIR"), "/shell.html"));

/// Keep user input and popup navigation away from local files, script URLs and
/// registered application protocols. Never reinterpret a blocked URL as a search.
pub fn web_url(raw: &str) -> Option<String> {
    let u = Url::parse(raw).ok()?;
    (matches!(u.scheme(), "https" | "http")
        && u.has_host()
        && u.username().is_empty()
        && u.password().is_none())
    .then(|| u.into())
}

pub fn resolve(raw: &str, engine: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() || s.len() > 8192 || s.chars().any(char::is_control) {
        return None;
    }
    let authority = s.split(['/', '?', '#']).next()?;
    let host = authority.split(':').next()?;
    let local = host.eq_ignore_ascii_case("localhost")
        || host == "127.0.0.1"
        || host == "0.0.0.0"
        || authority.starts_with("[::1]");
    if !s.contains(char::is_whitespace)
        && (local || host.contains('.') || authority.starts_with('['))
        && !s.contains("://")
        && !authority.contains('@')
    {
        return web_url(&format!("{}://{s}", if local { "http" } else { "https" }));
    }
    if Url::parse(s).is_ok()
        || s.starts_with("//")
        || s.starts_with('\\')
        || (!s.contains(char::is_whitespace) && s.contains("://"))
    {
        return web_url(s);
    }
    let mut u = Url::parse(match engine {
        "DuckDuckGo" => "https://duckduckgo.com/",
        "Bing" => "https://www.bing.com/search",
        _ => "https://www.google.com/search",
    })
    .ok()?;
    u.query_pairs_mut().append_pair("q", s);
    Some(u.into())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Link {
    pub title: String,
    pub url: String,
}
fn links(items: &[(&str, &str)]) -> Vec<Link> {
    items
        .iter()
        .map(|(title, domain)| Link {
            title: title.to_string(),
            url: format!("https://{domain}/"),
        })
        .collect()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub bookmarks: Vec<Link>,
    pub shortcuts: Vec<Link>,
    pub history: Vec<Link>,
    pub spaces: std::collections::BTreeMap<String, Vec<Link>>,
    pub wallpaper: String,
    pub engine: String,
    pub bar: bool,
    pub dark: bool,
    pub restore: bool,
    pub welcomed: bool,
    pub adblock: bool,
    pub rules: std::collections::BTreeSet<String>,
    pub allow_ads: std::collections::BTreeSet<String>,
    pub battery: bool,

    pub suggestions: bool,
    pub system: bool,
    pub compact: bool,
    pub dense: bool,
    pub clock: bool,
    pub accent: String,
    pub home_button: bool,
    pub tracking: String,
    pub timeout: u64,
    pub limit: u64,
    pub pinned: Vec<usize>,
    pub groups: Vec<String>,
    pub folders: std::collections::BTreeMap<String, String>,
    pub visits: std::collections::BTreeMap<String, u32>,
    pub frequent: bool,
    pub session: Vec<Link>,
    pub index: usize,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            bookmarks: links(&[
                ("Gmail", "mail.google.com"),
                ("YouTube", "www.youtube.com"),
                ("Maps", "maps.google.com"),
                ("Drive", "drive.google.com"),
                ("GitHub", "github.com"),
                ("Calendar", "calendar.google.com"),
            ]),
            shortcuts: links(&[
                ("YouTube", "www.youtube.com"),
                ("Gmail", "mail.google.com"),
                ("GitHub", "github.com"),
                ("Drive", "drive.google.com"),
                ("Reddit", "www.reddit.com"),
                ("Wikipedia", "www.wikipedia.org"),
                ("Spotify", "open.spotify.com"),
            ]),
            history: vec![],
            spaces: Default::default(),
            wallpaper: "dawn".into(),
            engine: "Google".into(),
            bar: true,
            dark: false,
            restore: false,
            welcomed: false,
            adblock: true,
            rules: Default::default(),
            allow_ads: Default::default(),
            battery: true,
            suggestions: true,
            system: false,
            compact: false,
            dense: false,
            clock: true,
            accent: "blue".into(),
            home_button: true,
            tracking: "balanced".into(),
            timeout: 0,
            limit: 0,
            pinned: vec![],
            groups: vec![],
            folders: Default::default(),
            visits: Default::default(),
            frequent: false,
            session: vec![],
            index: 0,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Tab {
    pub id: u64,
    #[serde(flatten)]
    pub link: Link,
    pub loading: bool,
    pub back: bool,
    pub forward: bool,
    pub zoom: u32,
    pub asleep: bool,
    pub crashed: bool,
    pub muted: bool,
    pub pinned: bool,
    pub group: String,
    pub audio: bool,
    pub suspended: bool,
    pub favicon: Option<String>,
}
impl Tab {
    fn new(id: u64, link: Link) -> Self {
        Self {
            id,
            link,
            loading: false,
            back: false,
            forward: false,
            zoom: 100,
            asleep: false,
            crashed: false,
            muted: false,
            pinned: false,
            group: String::new(),
            audio: false,
            suspended: false,
            favicon: None,
        }
    }
}
fn home() -> Link {
    Link {
        title: "New Tab".into(),
        url: String::new(),
    }
}

#[derive(Debug, Serialize)]
pub struct Browser {
    pub tabs: Vec<Tab>,
    pub active: u64,
    pub profile: Profile,
    pub private: bool,
    closed: VecDeque<Link>,
    #[serde(skip)]
    serial: u64,
}

#[derive(Debug, PartialEq, Serialize)]
pub enum Effect {
    None,
    Navigate(String),
    Quit,
    Back,
    Forward,
    Reload,
    Stop,
    Downloads,
    Print,
    Private,
    Invalid,
}

impl Browser {
    pub fn new(mut profile: Profile, private: bool) -> Self {
        let mut tabs = vec![];
        if private {
            profile.history.clear();
            profile.spaces.clear();
            profile.session.clear();
            profile.visits.clear();
            profile.restore = false;
        }
        if profile.restore {
            for link in profile.session.drain(..) {
                if link.url.is_empty() || web_url(&link.url).is_some() {
                    let mut tab = Tab::new(tabs.len() as u64 + 1, link);
                    tab.asleep = !tab.link.url.is_empty();
                    tab.pinned = profile.pinned.contains(&tabs.len());
                    if let Some(group) = profile.groups.get(tabs.len()) {
                        tab.group.clone_from(group);
                    }
                    tabs.push(tab);
                }
            }
        }
        if tabs.is_empty() {
            tabs.push(Tab::new(1, home()));
        }
        profile.pinned.clear();
        profile.groups.clear();
        let current = profile.index.min(tabs.len() - 1);
        tabs[current].asleep = false;
        Self {
            active: tabs[current].id,
            serial: tabs.len() as u64,
            tabs,
            profile,
            private,
            closed: VecDeque::new(),
        }
    }
    pub fn index(&self) -> usize {
        self.tabs.iter().position(|t| t.id == self.active).unwrap()
    }
    pub fn current(&self) -> &Tab {
        &self.tabs[self.index()]
    }
    pub fn snapshot(&self) -> Profile {
        let mut p = self.profile.clone();
        p.session.clear();
        if p.restore && !self.private {
            p.session = self.tabs.iter().map(|t| t.link.clone()).collect();
            p.index = self.index();
            p.pinned = self
                .tabs
                .iter()
                .enumerate()
                .filter_map(|(i, t)| t.pinned.then_some(i))
                .collect();
            p.groups = self.tabs.iter().map(|t| t.group.clone()).collect();
        }
        p
    }
    fn add(&mut self, link: Link) {
        self.serial += 1;
        self.active = self.serial;
        self.tabs.push(Tab::new(self.active, link));
    }
    // Keep the URL, position and group. Never automatically retry a page
    // that has crashed the renderer or resubmit the original request body.
    pub fn renderer_failed(&mut self, id: u64) {
        if let Some(t) = self
            .tabs
            .iter_mut()
            .find(|t| t.id == id && !t.link.url.is_empty())
        {
            t.crashed = true;
            t.loading = false;
            t.suspended = false;
            t.audio = false;
            t.back = false;
            t.forward = false;
        }
    }

    pub fn update(
        &mut self,
        id: u64,
        uri: &str,
        title: &str,
        back: bool,
        forward: bool,
        finished: Option<bool>,
    ) {
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id && !t.asleep) else {
            return;
        };
        tab.back = back;
        tab.forward = forward;
        if finished.is_some() {
            tab.loading = false
        }
        let Some(url) = web_url(uri) else { return };
        let title = if title.trim().is_empty() {
            url.clone()
        } else {
            title.chars().take(200).collect()
        };
        tab.link = Link { title, url };
        if finished == Some(true) && !self.private {
            let h = &mut self.profile.history;
            h.retain(|l| l.url != tab.link.url);
            h.insert(0, tab.link.clone());
            if h.len() > 500 {
                if let Some(l) = h.pop() {
                    self.profile.visits.remove(&l.url);
                }
            }
            let visits = self.profile.visits.entry(tab.link.url.clone()).or_default();
            *visits = visits.saturating_add(1);
        }
    }
    pub fn act(&mut self, v: &Value) -> Effect {
        let command = v["cmd"].as_str().unwrap_or_default();
        let text = v["text"].as_str().unwrap_or_default();
        let id = v["id"].as_u64().unwrap_or(self.active);
        let target = self.tabs.iter().position(|t| t.id == id);
        let current = self.index();
        let link = self.tabs[current].link.clone();
        let p = &mut self.profile;
        match command {
            "finishWelcome" => {
                if !self.private {
                    p.welcomed = true;
                    if v["skip"] != true {
                        if let Some(engine @ ("Google" | "DuckDuckGo" | "Bing")) =
                            v["engine"].as_str()
                        {
                            p.engine = engine.into();
                        }
                        p.dark = v["appearance"] == "Dark";
                        p.system = v["appearance"] == "System";
                        p.adblock = v["block"] == true;
                        p.timeout = if v["saver"] == true { 15 } else { 0 };
                        p.restore = v["restore"] == true;
                    }
                }
            }
            "ruleAdd" => {
                if let Some(rule) = protection::normalize_rule(text) {
                    if p.rules.len() < 64 {
                        p.rules.insert(rule);
                    } else {
                        return Effect::Invalid;
                    }
                } else {
                    return Effect::Invalid;
                }
            }
            "ruleDelete" => {
                p.rules.remove(text);
            }
            "adblock" => p.adblock = !p.adblock,
            "battery" => p.battery = !p.battery,
            "suggestions" => p.suggestions = !p.suggestions,
            "allowAds" => {
                if let Some(site) = protection::host(&link.url) {
                    if !p.allow_ads.remove(&site) {
                        p.allow_ads.insert(site);
                    }
                }
            }
            "unallow" => {
                p.allow_ads.remove(text);
            }
            "new" => self.add(home()),
            "open" | "go" => {
                let Some(url) = resolve(text, &p.engine) else {
                    return Effect::Invalid;
                };
                if command == "open" {
                    self.add(home());
                }
                let i = self.index();
                let tab = &mut self.tabs[i];
                tab.link = Link {
                    title: url.clone(),
                    url: url.clone(),
                };
                tab.crashed = false;
                tab.loading = true;
                return Effect::Navigate(url);
            }
            "home" => self.tabs[current] = Tab::new(self.active, home()),
            "switch" => {
                if let Some(i) = target {
                    self.active = self.tabs[i].id;
                }
            }
            "next" | "prev" => {
                let n = self.tabs.len();
                self.active =
                    self.tabs[(current + if command == "next" { 1 } else { n - 1 }) % n].id;
            }
            "move" => {
                if let Some(i) = target {
                    let to = v["to"].as_u64().unwrap_or(0) as usize;
                    if to < self.tabs.len() && self.tabs[i].pinned == self.tabs[to].pinned {
                        let tab = self.tabs.remove(i);
                        self.tabs.insert(to, tab);
                    }
                }
            }
            "close" => {
                if let Some(i) = target {
                    if self.tabs.len() == 1 {
                        return Effect::Quit;
                    }
                    let removed = self.tabs.remove(i);
                    self.closed.push_front(removed.link);
                    self.closed.truncate(20);
                    if id == self.active {
                        self.active = self.tabs[i.min(self.tabs.len() - 1)].id;
                    }
                }
            }
            "saveSpace" if !self.private => {
                let name = text.trim();
                let mut seen = std::collections::HashSet::new();
                let links: Vec<_> = self
                    .tabs
                    .iter()
                    .map(|t| &t.link)
                    .filter(|l| !l.url.is_empty() && seen.insert(&l.url))
                    .take(41)
                    .cloned()
                    .collect();
                if name.is_empty()
                    || name.chars().any(char::is_control)
                    || name.chars().count() > 48
                    || p.spaces.len() >= 16
                    || p.spaces.contains_key(name)
                    || !(1..=40).contains(&links.len())
                {
                    return Effect::Invalid;
                }
                p.spaces.insert(name.into(), links);
            }
            "deleteSpace" if !self.private => {
                p.spaces.remove(text);
            }
            "openSpace" if !self.private => {
                if let Some(links) = p.spaces.get(text) {
                    // Reuse live pages without changing their groups or pinning.
                    // Only the first link needs an active controller.
                    let mut first = None;
                    for link in links.iter().take(40) {
                        let Some(url) = web_url(&link.url) else {
                            continue;
                        };
                        let tab_id = if let Some(t) = self.tabs.iter().find(|t| t.link.url == url) {
                            t.id
                        } else {
                            self.serial += 1;
                            let mut t = Tab::new(
                                self.serial,
                                Link {
                                    url,
                                    title: link.title.clone(),
                                },
                            );
                            t.asleep = true;
                            self.tabs.push(t);
                            self.serial
                        };
                        first.get_or_insert(tab_id);
                    }
                    if let Some(id) = first {
                        self.active = id;
                    }
                }
            }
            "reopen" => {
                let index = v["index"].as_u64().unwrap_or(0) as usize;
                if let Some(l) = self.closed.remove(index) {
                    self.add(l);
                }
            }
            "duplicate" => {
                if let Some(i) = target {
                    self.add(self.tabs[i].link.clone());
                }
            }
            "pin" => {
                if let Some(i) = target {
                    let mut t = self.tabs.remove(i);
                    t.pinned = !t.pinned;
                    t.group.clear();
                    let at = self.tabs.iter().take_while(|t| t.pinned).count();
                    self.tabs.insert(at, t);
                }
            }
            "group" if matches!(text, "" | "blue" | "purple" | "green" | "orange") => {
                if let Some(i) = target {
                    if !self.tabs[i].pinned {
                        self.tabs[i].group = text.into();
                        if !text.is_empty() {
                            let tab = self.tabs.remove(i);
                            let pos = self
                                .tabs
                                .iter()
                                .rposition(|t| t.group == text)
                                .map_or(i, |i| i + 1);
                            self.tabs.insert(pos, tab);
                        }
                    }
                }
            }
            "tracking" if matches!(text, "basic" | "balanced" | "strict") => {
                p.tracking = text.into()
            }
            "timeout" => {
                p.timeout = match text {
                    "5" => 5,
                    "15" => 15,
                    "30" => 30,
                    "60" => 60,
                    _ => 0,
                }
            }
            "limit" => {
                p.limit = match text {
                    "512" => 512,
                    "1024" => 1024,
                    "2048" => 2048,
                    "4096" => 4096,
                    _ => 0,
                }
            }
            "system" => p.system = !p.system,
            "home_button" => p.home_button = !p.home_button,
            "frequent" => p.frequent = !p.frequent,
            "dense" => p.dense = !p.dense,
            "clock" => p.clock = !p.clock,
            "compact" => p.compact = !p.compact,
            "accent" if matches!(text, "blue" | "purple" | "green" | "orange") => {
                p.accent = text.into()
            }
            "reset" => {
                *p = Profile {
                    welcomed: true,
                    bookmarks: std::mem::take(&mut p.bookmarks),
                    spaces: std::mem::take(&mut p.spaces),
                    history: std::mem::take(&mut p.history),
                    visits: std::mem::take(&mut p.visits),
                    folders: std::mem::take(&mut p.folders),
                    shortcuts: std::mem::take(&mut p.shortcuts),
                    ..Profile::default()
                };
            }
            "mute" => {
                if let Some(i) = target {
                    self.tabs[i].muted = !self.tabs[i].muted;
                }
            }
            "bookmark" if !link.url.is_empty() => {
                if p.bookmarks.iter().any(|l| l.url == link.url) {
                    p.bookmarks.retain(|l| l.url != link.url);
                    p.folders.remove(&link.url);
                } else {
                    p.bookmarks.push(link);
                }
            }
            "remove" => {
                p.bookmarks.retain(|l| l.url != text);
                p.folders.remove(text);
            }
            "folder" if p.bookmarks.iter().any(|l| l.url == text) => {
                let name = v["name"]
                    .as_str()
                    .unwrap_or("")
                    .trim()
                    .chars()
                    .take(48)
                    .collect::<String>();
                if name.is_empty() {
                    p.folders.remove(text);
                } else {
                    p.folders.insert(text.into(), name);
                }
            }
            "sortmark" => {
                let a = v["from"].as_u64().unwrap_or(u64::MAX) as usize;
                let b = v["to"].as_u64().unwrap_or(u64::MAX) as usize;
                if a < p.bookmarks.len() && b < p.bookmarks.len() {
                    let l = p.bookmarks.remove(a);
                    p.bookmarks.insert(b, l);
                }
            }
            "import" => {
                if let Some(items) = v["items"].as_array() {
                    let mut known: std::collections::HashSet<String> =
                        p.bookmarks.iter().map(|b| b.url.clone()).collect();
                    for item in items.iter().take(5000) {
                        if let Some(url) = item["url"].as_str().and_then(web_url) {
                            if known.insert(url.clone()) {
                                let title = item["title"]
                                    .as_str()
                                    .unwrap_or(&url)
                                    .chars()
                                    .take(200)
                                    .collect();
                                p.bookmarks.push(Link { title, url });
                            }
                        }
                    }
                }
            }
            "forget" => {
                p.history.retain(|l| l.url != text);
                p.visits.remove(text);
            }
            "clear" => {
                p.history.clear();
                p.visits.clear();
                self.closed.clear();
            }
            "shortcut" => {
                let Some(url) = web_url(text) else {
                    return Effect::Invalid;
                };
                let title = v["name"]
                    .as_str()
                    .unwrap_or("")
                    .trim()
                    .chars()
                    .take(36)
                    .collect::<String>();
                if title.is_empty() {
                    return Effect::Invalid;
                }
                let old = v["old"].as_str().unwrap_or("");
                p.shortcuts.retain(|l| l.url != url && l.url != old);
                if p.shortcuts.len() < 10 {
                    p.shortcuts.push(Link { title, url });
                }
            }
            "unpin" => p.shortcuts.retain(|l| l.url != text),
            "theme" if matches!(text, "dawn" | "dusk" | "night" | "plain" | "custom") => {
                p.wallpaper = text.into()
            }
            "engine" if matches!(text, "Google" | "DuckDuckGo" | "Bing") => p.engine = text.into(),
            "dark" => {
                p.dark = !p.dark;
                p.system = false;
            }
            "bar" => p.bar = !p.bar,
            "restore" => p.restore = !p.restore,
            "zoom" => {
                let z = &mut self.tabs[current].zoom;
                *z = match text {
                    "+" => (*z + 10).min(300),
                    "-" => (*z - 10).max(30),
                    _ => 100,
                };
            }
            "back" => return Effect::Back,
            "forward" => return Effect::Forward,
            "reload" => {
                self.tabs[current].crashed = false;
                return Effect::Reload;
            }
            "stop" => return Effect::Stop,
            "downloads" => return Effect::Downloads,
            "print" => return Effect::Print,
            "private" => return Effect::Private,
            "quit" => return Effect::Quit,
            _ => {}
        }
        let idx = self.index();
        self.tabs[idx].asleep = false;
        self.tabs[idx].suspended = false;
        Effect::None
    }
}
