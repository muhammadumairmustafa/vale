use serde_json::{json, Value};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
    fs,
    path::{Path, PathBuf},
    sync::mpsc,
};
use vale_browser::{manifest, web_url, Browser, Effect, Profile, SHELL};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{w, Interface, BOOL, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
mod extensions;
mod filter;
mod frame;
#[cfg(test)]
mod windows_tests;
const WELCOME: &str = include_str!(concat!(env!("OUT_DIR"), "/welcome.html"));
const SERVICE: u64 = u64::MAX;
mod resources;
mod view;
use frame::Frame;
use view::View;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

enum Event {
    Reply(Value),
    Flush,
    Idle,
    Suspended(u64),
    Icon(u64, String),
    Audio(u64, bool),
    Notice(&'static str),
    Command(Value),
    Created(u64, windows::core::Result<ICoreWebView2Controller>),
    Resize,
    Key(&'static str, u32),
    PageFocus,
    RendererGone(u64),
    Loading(u64),
    Update(u64, Option<bool>),
    Zoom(u64),
}
thread_local! {static EVENTS:RefCell<VecDeque<Event>>=const{RefCell::new(VecDeque::new())};}
fn queue(hwnd: HWND, event: Event) {
    // A single navigation can queue source, history and title notifications
    // together. They all read the latest snapshot when dispatched.
    EVENTS.with_borrow_mut(|q| {
        if let Event::Update(id, _) = &event {
            if matches!(q.back(),Some(Event::Update(last,None)) if last==id) {
                q.pop_back();
            }
        }
        q.push_back(event);
    });
    unsafe {
        let _ = PostMessageW(Some(hwnd), WM_APP, WPARAM(0), LPARAM(0));
    }
}

struct App {
    frame: Frame,
    first: bool,
    policy: filter::SharedPolicy,
    service: Option<View>,
    deferred: Vec<Value>,
    review: Option<(PathBuf, manifest::Review)>,
    env: ICoreWebView2Environment,
    b: Browser,
    profile: PathBuf,
    shell: Option<View>,
    pages: HashMap<u64, View>,
    pending: HashSet<u64>,
    prepared: Option<(u64, ICoreWebView2Controller)>,
    ready: bool,
    saved: Vec<u8>,
    persona: String,
    secondary: bool,
}
impl App {
    unsafe fn sync_policy(&self) -> Result<()> {
        let p = &self.b.profile;
        let updated = vale_browser::protection::Policy {
            enabled: p.adblock,
            allowed: p.allow_ads.clone(),
            rules: p.rules.clone(),
        };
        if updated.enabled != self.policy.borrow().enabled
            || updated.rules != self.policy.borrow().rules
        {
            for v in self.pages.values() {
                filter::update(&v.web, &self.policy.borrow(), &updated)?;
            }
        }
        self.policy.replace(updated);
        Ok(())
    }
    unsafe fn service_command(&mut self, data: Value) -> Result<()> {
        let h = self.frame.hwnd;
        let cmd = data["cmd"].as_str().unwrap_or("");
        if self.b.private
            && !matches!(
                cmd,
                "cookieList"
                    | "forgetCookies"
                    | "siteList"
                    | "resetSite"
                    | "clearData"
                    | "downloads"
            )
        {
            return self
                .send(json!({"extensionError":"Extensions are disabled in private windows."}));
        }
        let Some(v) = self
            .pages
            .get(&self.b.active)
            .or_else(|| self.pages.values().next())
            .or(self.service.as_ref())
        else {
            if self.deferred.is_empty() {
                view::create(&self.env, &self.frame, self.b.private, SERVICE)?;
            }
            self.deferred.push(data);
            return Ok(());
        };
        let profile = resources::profile(&v.web)?;
        match cmd {
            "cookieList" => resources::cookies(h, &v.web, None),
            "forgetCookies" => resources::cookies(
                h,
                &v.web,
                Some(data["text"].as_str().ok_or("Missing domain")?.into()),
            ),
            "siteList" | "resetSite" => extensions::permissions(h, &profile, &data),
            "clearData" => resources::clear(h, &v.web, data["text"].as_str().unwrap_or("")),
            "downloads" => {
                v.web
                    .cast::<ICoreWebView2_9>()?
                    .OpenDefaultDownloadDialog()?;
                Ok(())
            }
            _ => {
                let dir = if cmd == "installExtension" {
                    let (path, previous) =
                        self.review.take().ok_or("Choose an extension first.")?;
                    if manifest::review(&path)? != previous {
                        return Err("The manifest changed. Review the folder again.".into());
                    }
                    Some(path)
                } else {
                    None
                };
                extensions::apply(h, &profile, &data, dir)
            }
        }
    }
    fn persist(&mut self) -> Result<()> {
        if self.b.private || self.first {
            return Ok(());
        }
        // A second window shares the same profile. Serialize writes and
        // preserve fields changed by other windows since our last flush.
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.profile.with_extension("lock"))?;
        lock.lock()?;
        let mut data = serde_json::to_value(self.b.snapshot())?;
        let bytes = serde_json::to_vec(&data)?;
        if bytes == self.saved {
            return Ok(());
        }
        if self.profile.exists() {
            let remote: Value = serde_json::from_slice(&fs::read(&self.profile)?)?;
            let old: Value = serde_json::from_slice(&self.saved).unwrap_or_default();
            if let Some(fields) = data.as_object_mut() {
                for (key, local) in fields {
                    let session = matches!(key.as_str(), "session" | "pinned" | "groups" | "index");
                    if (self.secondary && session) || *local == old[key.as_str()] {
                        if let Some(value) = remote.get(key.as_str()) {
                            local.clone_from(value);
                        }
                    }
                }
            }
        }
        let temp = self
            .profile
            .with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, serde_json::to_vec(&data)?)?;
        fs::rename(temp, &self.profile)?;
        self.saved = bytes;
        Ok(())
    }
    unsafe fn schedule_save(&mut self) -> Result<()> {
        if !self.b.private && SetTimer(Some(self.frame.hwnd), 74, 350, None) == 0 {
            self.persist()?;
        }
        Ok(())
    }
    fn new_window(&self, persona: &str, private: bool, url: Option<String>) -> Result<()> {
        let mut child = std::process::Command::new(std::env::current_exe()?);
        child
            .arg("--new-window")
            .arg(format!("--profile={persona}"));
        if private {
            child.arg("--private");
        }
        if let Some(url) = url {
            child.arg(url);
        }
        child.spawn()?;
        Ok(())
    }
    unsafe fn send(&self, data: Value) -> Result<()> {
        if let Some(v) = &self.shell {
            if self.ready {
                v.send(&data)?;
            }
        }
        Ok(())
    }
    unsafe fn resize(&self) -> Result<()> {
        let home = self.first || self.b.current().crashed || self.b.current().link.url.is_empty();
        let (full, page) = self.frame.layout(home)?;
        if let Some(v) = &self.shell {
            v.ctrl.SetBounds(full)?;
            v.ctrl.NotifyParentWindowPositionChanged()?;
        }
        if let Some(v) = self.pages.get(&self.b.active) {
            v.ctrl.SetBounds(page)?;
            v.ctrl.NotifyParentWindowPositionChanged()?;
        }
        Ok(())
    }
    unsafe fn discard_prepared(&mut self) {
        let _ = KillTimer(Some(self.frame.hwnd), 78);
        if let Some((_, controller)) = self.prepared.take() {
            let _ = controller.Close();
        }
    }
    // Prepare one blank controller on typing. No URL, page listeners or
    // network prediction until the user actually commits a navigation.
    unsafe fn prepare_page(&mut self) {
        let id = self.b.active;
        if !self.ready
            || self.first
            || self.b.private
            || !self.b.current().link.url.is_empty()
            || self.prepared.is_some()
            || !self.pending.insert(id)
        {
            return;
        }
        if view::create(&self.env, &self.frame, false, id).is_err() {
            self.pending.remove(&id);
        }
    }
    unsafe fn reconcile(&mut self, focus: bool) -> Result<()> {
        let active = self.b.active;
        if self.prepared.as_ref().is_some_and(|(id, _)| *id != active) {
            self.discard_prepared();
        }
        // Reconcile in one pass. Avoid repeated cross-process property writes
        // when an unrelated command (bookmark, theme, etc.) arrives.
        let mut live = HashSet::with_capacity(self.pages.len());
        for tab in &self.b.tabs {
            if tab.asleep || tab.crashed || tab.link.url.is_empty() {
                continue;
            }
            if let Some(view) = self.pages.get_mut(&tab.id) {
                live.insert(tab.id);
                let visible = tab.id == active;
                if visible != view.visible {
                    if visible {
                        view.used = std::time::Instant::now();
                        view.web.cast::<ICoreWebView2_3>()?.Resume()?;
                    }
                    view.ctrl.SetIsVisible(visible)?;
                    view.visible = visible;
                }
                if view.muted != tab.muted {
                    view.web.cast::<ICoreWebView2_8>()?.SetIsMuted(tab.muted)?;
                    view.muted = tab.muted;
                }
            }
        }
        self.pages.retain(|id, _| live.contains(id));
        if !self.b.current().crashed
            && !self.b.current().link.url.is_empty()
            && !self.pages.contains_key(&active)
            && self.pending.insert(active)
        {
            if let Some((_, controller)) = self.prepared.take() {
                let _ = KillTimer(Some(self.frame.hwnd), 78);
                queue(self.frame.hwnd, Event::Created(active, Ok(controller)));
            } else if let Err(err) = view::create(&self.env, &self.frame, self.b.private, active) {
                self.pending.remove(&active);
                return Err(err);
            }
        }
        self.resize()?;
        if focus {
            if let Some(view) = self.pages.get(&active).or(self.shell.as_ref()) {
                view.focus();
            }
        }
        Ok(())
    }
    unsafe fn state(&self) -> Result<()> {
        if !self.ready {
            return Ok(());
        }
        let title = format!("{} — Vale", self.b.current().link.title);
        SetWindowTextW(self.frame.hwnd, &HSTRING::from(title))?;
        let mut data = serde_json::to_value(&self.b)?;
        data["persona"] = json!(self.persona);
        self.send(data)
    }
    unsafe fn handle(&mut self, event: Event) -> Result<()> {
        let h = self.frame.hwnd;
        match event {
            Event::Reply(value) => return self.send(value),
            Event::Resize => return self.resize(),
            Event::Notice(text) => return self.send(json!({"error":text})),
            Event::Flush => return self.persist(),
            Event::Idle => return self.sleep_background(false),
            Event::Icon(id, png) => {
                if let Some(t) = self.b.tabs.iter_mut().find(|t| t.id == id) {
                    t.favicon = Some(png);
                }
            }
            Event::Audio(id, audio) => {
                if let Some(t) = self.b.tabs.iter_mut().find(|t| t.id == id) {
                    t.audio = audio;
                }
            }
            Event::Suspended(id) => {
                if let Some(v) = self.pages.get(&id) {
                    if id == self.b.active {
                        v.web.cast::<ICoreWebView2_3>()?.Resume()?;
                    } else if let Some(t) = self.b.tabs.iter_mut().find(|t| t.id == id) {
                        t.suspended = true;
                    }
                }
            }
            Event::Created(id, result) => {
                self.pending.remove(&id);
                if id == SERVICE {
                    let commands = std::mem::take(&mut self.deferred);
                    let ctrl = match result {
                        Ok(ctrl) => ctrl,
                        Err(err) => return self.send(json!({"extensionError":err.to_string()})),
                    };
                    let v = View::attach(ctrl, h, id)?;
                    v.ctrl.SetIsVisible(false)?;
                    self.service = Some(v);
                    for command in commands {
                        if let Err(err) = self.service_command(command) {
                            self.send(json!({"extensionError":err.to_string()}))?;
                        }
                    }
                    return Ok(());
                }
                if id == self.b.active && self.b.current().link.url.is_empty() {
                    if let Ok(ctrl) = result {
                        self.discard_prepared();
                        self.prepared = Some((id, ctrl));
                        if SetTimer(Some(h), 78, 12000, None) == 0 {
                            self.discard_prepared();
                        }
                    }
                    return Ok(());
                }
                let ctrl = match result {
                    Ok(ctrl) => ctrl,
                    Err(error) if id == 0 => return Err(error.into()),
                    Err(_) => {
                        if let Some(t) = self.b.tabs.iter_mut().find(|t| t.id == id) {
                            t.loading = false;
                        }
                        self.state()?;
                        return self.send(json!({"error":"Unable to open page. Try reloading."}));
                    }
                };
                if id == 0 {
                    let v = View::attach(ctrl, h, 0)
                        .map_err(|err| format!("Setting up browser controls failed: {err}"))?;
                    v.ctrl.SetIsVisible(true)?;
                    self.shell = Some(v);
                    self.resize()?;
                    self.shell.as_ref().unwrap().load_shell(self.first)?;
                    return Ok(());
                }
                let Some(t) = self
                    .b
                    .tabs
                    .iter()
                    .find(|t| t.id == id && !t.asleep && !t.link.url.is_empty())
                else {
                    ctrl.Close()?;
                    return Ok(());
                };
                let v = View::attach(ctrl, h, id)?;
                filter::attach(&v.web, &self.env, self.policy.clone(), v.blocked.clone())?;
                if !self.b.private {
                    resources::preferences(&v.web, &self.b.profile)?;
                }
                self.service.take();
                v.ctrl.SetZoomFactor(t.zoom as f64 / 100.)?;
                v.web.Navigate(&HSTRING::from(&t.link.url))?;
                self.pages.insert(id, v);
                self.reconcile(id == self.b.active)?;
            }
            Event::Key(action, key) => {
                if self.first {
                    return Ok(());
                }
                if action == "number" {
                    let i = if key == 57 {
                        self.b.tabs.len() - 1
                    } else {
                        (key - 49) as usize
                    };
                    if let Some(t) = self.b.tabs.get(i) {
                        return self.command(json!({"cmd":"switch","id":t.id}));
                    }
                    return Ok(());
                }
                if matches!(
                    action,
                    "focus" | "commands" | "new" | "history" | "bookmarks" | "tabs"
                ) {
                    if self.frame.full.is_some() {
                        self.frame.fullscreen()?;
                    }
                    if let Some(s) = &self.shell {
                        s.focus();
                    }
                }
                if action == "escape" && self.frame.full.is_some() {
                    self.frame.fullscreen()?;
                }
                return self.send(json!({"action":action}));
            }
            Event::Command(data) => return self.command(data),
            Event::PageFocus => return self.send(json!({"dismiss":true})),
            Event::RendererGone(id) => {
                if self.pages.remove(&id).is_some() {
                    self.b.renderer_failed(id);
                    self.reconcile(id == self.b.active)?;
                }
            }
            Event::Loading(id) => {
                if !self.pages.contains_key(&id) {
                    return Ok(());
                }
                if let Some(t) = self.b.tabs.iter_mut().find(|t| t.id == id) {
                    t.loading = true;
                    t.favicon = None;
                }
            }
            Event::Update(id, done) => {
                if let Some(view) = self.pages.get(&id) {
                    view.update(&mut self.b, id, done)?;
                    if done.is_some() {
                        self.schedule_save()?;
                    }
                }
            }
            Event::Zoom(id) => {
                if let Some(view) = self.pages.get(&id) {
                    let mut z = 1.;
                    view.ctrl.ZoomFactor(&mut z)?;
                    if let Some(t) = self.b.tabs.iter_mut().find(|t| t.id == id) {
                        t.zoom = (z * 100.).round().clamp(30., 300.) as u32;
                    }
                }
            }
        }
        self.state()
    }
    unsafe fn command(&mut self, data: Value) -> Result<()> {
        let h = self.frame.hwnd;
        let cmd = data["cmd"].as_str().unwrap_or_default();
        if self.first
            && !matches!(
                cmd,
                "welcomeReady" | "finishWelcome" | "drag" | "minimize" | "quit"
            )
        {
            return Ok(());
        }
        match cmd {
            "welcomeReady"=>{
                let _=KillTimer(Some(h),77);
                self.ready=true;
                let _=ShowWindow(h,SW_SHOW);
                SetWindowTextW(h,w!("Welcome to Vale"))?;
                return self.send(json!({"welcome":true}))
            }
            "finishWelcome" if self.first=>{
                self.b.act(&data);self.first=false;
                self.sync_policy()?;
                self.persist()?;
                self.ready=false;
                SetTimer(Some(h),77,20000,None);
                self.shell.as_ref().ok_or("Missing shell")?.load_shell(false)?;
                return Ok(())
            }
            "pickExtension" if !self.b.private=>{
                self.review=None;
                if let Some(path)=extensions::select_folder(h)?{
                    match manifest::review(&path){
                        Ok(info)=>{self.send(json!({"review":info.summary}))?;self.review=Some((path,info));}
                        Err(e)=>self.send(json!({"extensionError":e.to_string()}))?,
                    }
                }else{queue(h,Event::Command(json!({"cmd":"extensions"})));}
                return Ok(())
            }
            "cancelExtension"=>{self.review=None;return Ok(())}
            "extensions"|"installExtension"|"removeExtension"|"toggleExtension"|"cookieList"|"forgetCookies"|"siteList"|"resetSite"|"downloads"|"clearData"=>{
                if let Err(e)=self.service_command(data){self.send(json!({"extensionError":e.to_string()}))?;}
                return Ok(())
            }
            "blockCount"=>return self.send(json!({"blocked":self.pages.get(&self.b.active).map_or(0,|v|v.blocked.get()),"networks":vale_browser::protection::NETWORKS.len()})),
            "window" => {
                return self.new_window(
                    &self.persona,
                    self.b.private,
                    data["text"].as_str().and_then(web_url),
                )
            }
            "profile" => {
                let name = data["text"].as_str().unwrap_or("Default");
                if matches!(name, "Default" | "Work" | "Personal") {
                    self.new_window(name, false, None)?;
                }
                return Ok(());
            }
            "save" => {
                if let Some(v) = self.pages.get(&self.b.active) {
                    v.web.cast::<ICoreWebView2_25>()?.ShowSaveAsUI(
                        &ShowSaveAsUICompletedHandler::create(Box::new(|_, _| Ok(()))),
                    )?;
                }
                return Ok(());
            }
            "find" => {
                if let Some(v) = self.pages.get(&self.b.active) {
                    let options = self
                        .env
                        .cast::<ICoreWebView2Environment15>()?
                        .CreateFindOptions()?;
                    options.SetShouldHighlightAllMatches(true)?;
                    options.SetSuppressDefaultFindDialog(false)?;
                    v.focus();
                    v.web.cast::<ICoreWebView2_28>()?.Find()?.Start(
                        &options,
                        &FindStartCompletedHandler::create(Box::new(|_| Ok(()))),
                    )?;
                }
                return Ok(());
            }
            "systemSettings" => {
                std::process::Command::new("explorer.exe")
                    .arg("ms-settings:defaultapps")
                    .spawn()?;
                return Ok(());
            }
            "devtools" => {
                if let Some(v) = self.pages.get(&self.b.active) {
                    v.web.OpenDevToolsWindow()?;
                }
                return Ok(());
            }
            "hardReload" => {
                if let Some(v) = self.pages.get(&self.b.active) {
                    v.web.CallDevToolsProtocolMethod(
                        w!("Page.reload"),
                        w!(r#"{"ignoreCache":true}"#),
                        &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
                            |_, _| Ok(()),
                        )),
                    )?;
                }
                return Ok(());
            }
            "sleep" => return self.sleep_background(true),
            "memory" => {
                if IsIconic(h).as_bool() {return Ok(());}
                return self.send(match resources::memory(&self.env) {
                    Ok(m) if m.host>0 && m.count>1 => json!({"memory":m.total,"host":m.host,"processes":m.count,"expected":m.expected}),
                    _ => json!({"memory":null}),
                });
            }
            "wallpaper" if !self.b.private => {
                let value = data["text"].as_str().unwrap_or("");
                if value.starts_with("data:image/webp;base64,") && value.len() <= 1800000 {
                    fs::write(self.profile.with_file_name("wallpaper.txt"), value)?;
                    self.b.profile.wallpaper = "custom".into();
                    self.send(json!({"photo":value}))?;
                }
            }
            "export" => {
                let dir = self.profile.parent().ok_or("No profile directory")?;
                let name = dir.join("Vale bookmarks.html");
                let mut out=String::from("<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n<TITLE>Vale bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n");
                for item in &self.b.profile.bookmarks {
                    let escape = |s: &str| {
                        s.replace('&', "&amp;")
                            .replace('<', "&lt;")
                            .replace('>', "&gt;")
                            .replace('"', "&quot;")
                    };
                    out.push_str(&format!(
                        "<DT><A HREF=\"{}\">{}</A>\n",
                        escape(&item.url),
                        escape(&item.title)
                    ));
                }
                out.push_str("</DL><p>");
                fs::write(&name, out)?;
                std::process::Command::new("explorer.exe")
                    .arg(dir)
                    .spawn()?;
                return Ok(());
            }
            "layout" => {
                self.frame.height = data["height"].as_i64().unwrap_or(122) as i32;
                self.frame.popup = serde_json::from_value(data["box"].clone())?;
                return self.resize();
            }
            "preparePage" => {
                self.prepare_page();
                return Ok(());
            }
            "toolbarReady" if self.ready => {
                // Observable by Windows automation after the shell renders its initial state.
                SetPropW(h, w!("Vale.ToolbarReady"), Some(HANDLE(std::ptr::without_provenance_mut(1))))?;
                return Ok(());
            }
            "ready" => {
                let _=KillTimer(Some(h),77);
                self.ready = true;
                let _ = ShowWindow(h, SW_SHOW);
                if let Ok(value) = fs::read_to_string(self.profile.with_file_name("wallpaper.txt"))
                {
                    if value
                        .strip_prefix("data:image/webp;base64,")
                        .is_some_and(|s| {
                            s.bytes()
                                .all(|c| c.is_ascii_alphanumeric() || b"+/=".contains(&c))
                        })
                    {
                        self.send(json!({"photo":value}))?;
                    }
                }
            }
            "minimize" => {
                let _ = ShowWindow(h, SW_MINIMIZE);
                return Ok(());
            }
            "maximize" => {
                let _ = ShowWindow(
                    h,
                    if IsZoomed(h).as_bool() {
                        SW_RESTORE
                    } else {
                        SW_MAXIMIZE
                    },
                );
                return Ok(());
            }
            "drag" => {
                let _ = ReleaseCapture();
                SendMessageW(
                    h,
                    WM_NCLBUTTONDOWN,
                    Some(WPARAM(HTCAPTION as usize)),
                    Some(LPARAM(0)),
                );
                return Ok(());
            }
            "full" => {
                self.frame.fullscreen()?;
                return self.resize();
            }
            "escape" => {
                if self.frame.full.is_some() {
                    self.frame.fullscreen()?;
                }
                if let Some(v) = self.pages.get(&self.b.active) {
                    v.focus();
                }
                return Ok(());
            }
            _ => {}
        }
        let previous = self.b.active;
        let effect = self.b.act(&data);
        if matches!(
            cmd,
            "ready" | "adblock" | "allowAds" | "unallow" | "ruleAdd" | "ruleDelete" | "reset"
        ) {
            self.sync_policy()?;
        }
        if matches!(cmd, "tracking" | "reset") && !self.b.private {
            if let Some(v) = self.pages.values().next().or(self.service.as_ref()) {
                resources::preferences(&v.web, &self.b.profile)?;
            }
        }
        if matches!(cmd, "timeout" | "limit" | "ready" | "reset" | "battery") {
            if self.b.profile.battery || self.b.profile.timeout > 0 || self.b.profile.limit > 0 {
                SetTimer(Some(h), 73, 60000, None);
            } else {
                let _ = KillTimer(Some(h), 73);
            }
        }
        if previous != self.b.active {
            if let Some(v) = self.pages.get_mut(&previous) {
                v.used = std::time::Instant::now();
            }
        }
        let page = self.pages.get(&self.b.active);
        match effect {
            Effect::Quit => {
                let _ = self.persist();
                self.discard_prepared();
                self.pages.clear();
                self.shell.take();
                DestroyWindow(h)?;
                return Ok(());
            }
            Effect::Private => {
                self.new_window(&self.persona, true, None)?;
            }
            Effect::Invalid if cmd == "saveSpace" => return self.send(json!({"error":"Choose a new name and save up to 40 pages in a space. Limit 16 spaces."})),
            Effect::Invalid if cmd == "ruleAdd" => return self.send(
                json!({"error":"Enter a domain such as ads.example.org. Limit 64 extra rules."}),
            ),
            Effect::Invalid => {
                return self.send(json!({"error":"Enter a search or an HTTP or HTTPS address."}))
            }
            Effect::Navigate(url) => {
                if let Some(v) = page {
                    v.web.Navigate(&HSTRING::from(url))?;
                }
            }
            Effect::Downloads => {
                let view = page.or(self.shell.as_ref()).ok_or("No browser view")?;
                view.web
                    .cast::<ICoreWebView2_9>()?
                    .OpenDefaultDownloadDialog()?;
            }
            _ => {
                if let Some(v) = page {
                    match effect {
                        Effect::Back if self.b.current().back => v.web.GoBack()?,
                        Effect::Forward if self.b.current().forward => v.web.GoForward()?,
                        Effect::Reload => v.web.Reload()?,
                        Effect::Print => v
                            .web
                            .cast::<ICoreWebView2_16>()?
                            .ShowPrintUI(COREWEBVIEW2_PRINT_DIALOG_KIND_BROWSER)?,
                        Effect::Stop => v.web.Stop()?,
                        _ => {}
                    }
                }
            }
        }
        if cmd == "zoom" {
            if let Some(v) = page {
                v.ctrl.SetZoomFactor(self.b.current().zoom as f64 / 100.)?;
            }
        }
        self.reconcile(previous != self.b.active || matches!(cmd, "go" | "ready" | "switch"))?;
        self.state()?;
        self.schedule_save()
    }
}

pub fn run() -> Result<i32> {
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA unavailable")?)
        .join("Vale");
    let persona = std::env::args()
        .find_map(|s| s.strip_prefix("--profile=").map(String::from))
        .filter(|s| matches!(s.as_str(), "Work" | "Personal"))
        .unwrap_or_else(|| "Default".into());
    let root = if persona == "Default" {
        root
    } else {
        root.join("Profiles").join(&persona)
    };
    fs::create_dir_all(&root)?;
    let profile = root.join("profile.json");
    let saved = match fs::read(&profile) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
        Err(e) => return Err(e.into()),
    };
    let mut preferences: Profile = if saved.is_empty() {
        Profile::default()
    } else {
        serde_json::from_slice(&saved)?
    };
    let secondary = std::env::args().any(|s| s == "--new-window");
    if secondary {
        preferences.session.clear();
    }
    let private = std::env::args().any(|s| s == "--private");
    let mut b = Browser::new(preferences, private);
    if let Some(url) = std::env::args().skip(1).find_map(|s| web_url(&s)) {
        b.act(&json!({"cmd":"go","text":url}));
    }
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let first =
            !private && !secondary && !b.profile.welcomed && b.current().link.url.is_empty();
        let env = view::environment(
            &root.join(if private {
                "PrivateRuntime"
            } else {
                "WebView2"
            }),
            !private,
        )?;
        let frame = Frame::new()?;
        if first {
            frame.center_welcome()?;
        }
        let mut app = App {
            first,
            policy: Default::default(),
            service: None,
            deferred: Vec::new(),
            review: None,
            frame,
            env,
            b,
            profile,
            shell: None,
            pages: HashMap::new(),
            pending: HashSet::new(),
            prepared: None,
            ready: false,
            saved,
            persona,
            secondary,
        };
        // The toolbar and first-run page each acknowledge their own initialization.
        // Never strand an invisible process if the trusted document fails to start.
        SetTimer(Some(app.frame.hwnd), 77, 20000, None);
        view::create(&app.env, &app.frame, private, 0)
            .map_err(|err| format!("Creating browser controls failed: {err}"))?;
        // Begin the requested page while the trusted UI is still loading.
        // Install profile policy first, including the very first subresource.
        if !app.first && !app.b.current().link.url.is_empty() {
            app.sync_policy()?;
            app.reconcile(false)?;
        }
        let mut msg = MSG::default();
        loop {
            let status = GetMessageW(&mut msg, None, 0, 0).0;
            if status <= 0 {
                break;
            }
            if msg.message == WM_TIMER && msg.wParam.0 == 78 && msg.hwnd == app.frame.hwnd {
                app.discard_prepared();
                continue;
            }
            if msg.message == WM_TIMER
                && msg.wParam.0 == 77
                && msg.hwnd == app.frame.hwnd
                && !app.ready
            {
                return Err("The Vale interface did not respond within 20 seconds.".into());
            }
            if msg.message == WM_APP && msg.hwnd == app.frame.hwnd {
                while let Some(event) = EVENTS.with_borrow_mut(|q| q.pop_front()) {
                    if let Err(err) = app.handle(event) {
                        if !app.ready {
                            return Err(err);
                        }
                        let _ = app.send(json!({"error":format!("Vale: {err}")}));
                    }
                }
            } else {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        drop(app);
        CoUninitialize();
        Ok(0)
    }
}
