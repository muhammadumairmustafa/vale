//! WebView2 event sinks enqueue work. No WebView calls are made recursively
//! from synchronous accelerator callbacks.
use super::*;

use std::{cell::Cell, rc::Rc, time::Instant};
pub struct View {
    internal_navigation: Rc<Cell<bool>>,
    pub visible: bool,
    pub muted: bool,
    pub blocked: Rc<Cell<u32>>,
    pub used: Instant,
    pub protected: Rc<Cell<bool>>,
    pub ctrl: ICoreWebView2Controller,
    pub web: ICoreWebView2,
}
impl Drop for View {
    fn drop(&mut self) {
        unsafe {
            let _ = self.ctrl.Close();
        }
    }
}

pub unsafe fn environment(path: &Path, extensions: bool) -> Result<ICoreWebView2Environment> {
    let (tx, rx) = mpsc::channel();
    let handler =
        CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |result, env| {
            let _ = tx.send(result.and_then(|_| env.ok_or_else(|| E_POINTER.into())));
            Ok(())
        }));
    let options = CoreWebView2EnvironmentOptions::default();
    options.set_are_browser_extensions_enabled(extensions);
    let options: ICoreWebView2EnvironmentOptions = options.into();
    CreateCoreWebView2EnvironmentWithOptions(
        PCWSTR::null(),
        &HSTRING::from(path.as_os_str()),
        &options,
        &handler,
    )?;
    Ok(wait_with_pump(rx)??)
}

pub unsafe fn create(
    env: &ICoreWebView2Environment,
    frame: &Frame,
    private: bool,
    id: u64,
) -> Result<()> {
    let hwnd = frame.hwnd;
    let handler =
        CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |result, ctrl| {
            if let Some(c) = &ctrl {
                let _ = c.SetIsVisible(false);
            }
            queue(
                hwnd,
                Event::Created(
                    id,
                    result.and_then(|_| ctrl.ok_or_else(|| E_POINTER.into())),
                ),
            );
            Ok(())
        }));
    let e: ICoreWebView2Environment10 = env.cast()?;
    let opts = e.CreateCoreWebView2ControllerOptions()?;
    // Extensions installed on the content profile must never run in the trusted UI.
    if id == 0 {
        opts.SetProfileName(w!("ValeControls"))?;
    }
    opts.SetIsInPrivateModeEnabled(private)?;
    e.CreateCoreWebView2ControllerWithOptions(
        if id == 0 { frame.shell } else { frame.content },
        &opts,
        &handler,
    )?;
    Ok(())
}

unsafe fn shortcut(key: u32) -> Option<&'static str> {
    let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
    let shift = GetKeyState(VK_SHIFT.0 as i32) < 0;
    let alt = GetKeyState(VK_MENU.0 as i32) < 0;
    if alt && !ctrl {
        return match key {
            37 => Some("back"),
            39 => Some("forward"),
            _ => None,
        };
    }
    if !ctrl {
        return match key {
            123 => Some("devtools"),
            116 => Some(if shift { "hardReload" } else { "reload" }),
            122 => Some("full"),
            27 => Some("escape"),
            _ => None,
        };
    }
    if alt {
        return None;
    }
    Some(match (key, shift) {
        (84, true) => "reopen",
        (84, false) => "new",
        (78, true) => "private",
        (78, false) => "window",
        (87, _) | (115, _) => "close",
        (76, _) => "focus",
        (75, _) => "commands",
        (82, true) => "hardReload",
        (82, false) => "reload",
        (72, _) => "history",
        (74, _) => "downloads",
        (79, true) => "bookmarks",
        (68, false) => "bookmark",
        (66, true) => "bar",
        (65, true) => "tabs",
        (9, true) | (33, _) => "prev",
        (9, false) | (34, _) => "next",
        (80, false) => "print",
        (187, _) | (107, _) => "plus",
        (189, _) | (109, _) => "minus",
        (48, _) | (96, _) => "zoom",
        (49..=57, _) => "number",
        _ => return None,
    })
}

impl View {
    pub unsafe fn attach(ctrl: ICoreWebView2Controller, h: HWND, id: u64) -> Result<Self> {
        let web = ctrl.CoreWebView2()?;
        let mut token = 0;
        ctrl.add_AcceleratorKeyPressed(
            &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
                    let mut key = 0;
                    a.KeyEventKind(&mut kind)?;
                    a.VirtualKey(&mut key)?;
                    if kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                        || kind == COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
                    {
                        if let Some(action) = shortcut(key) {
                            if action != "escape" {
                                a.SetHandled(true)?;
                            }
                            queue(h, Event::Key(action, key));
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        ctrl.cast::<ICoreWebView2Controller4>()?
            .SetAllowExternalDrop(false)?;
        let settings = web.Settings()?;
        let protected = Rc::new(Cell::new(false));
        if id == 0 {
            settings.SetAreDevToolsEnabled(false)?;
            settings.SetAreDefaultContextMenusEnabled(false)?;
            settings.SetIsZoomControlEnabled(false)?;
            settings
                .cast::<ICoreWebView2Settings5>()?
                .SetIsPinchZoomEnabled(false)?;
            settings
                .cast::<ICoreWebView2Settings3>()?
                .SetAreBrowserAcceleratorKeysEnabled(false)?;
            settings.SetIsStatusBarEnabled(false)?;
            web.add_WebMessageReceived(
                &WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                    if let Some(a) = args {
                        let mut raw = PWSTR::null();
                        a.WebMessageAsJson(&mut raw)?;
                        if let Ok(data) = serde_json::from_str(&take_pwstr(raw)) {
                            queue(h, Event::Command(data))
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        } else {
            settings.SetIsWebMessageEnabled(false)?;
            // Err on the side of leaving a page running after a permission
            // request or download. The runtime continues to own the prompts.
            let guard = protected.clone();
            web.add_PermissionRequested(
                &PermissionRequestedEventHandler::create(Box::new(move |_, _| {
                    guard.set(true);
                    Ok(())
                })),
                &mut token,
            )?;
            let guard = protected.clone();
            web.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
                &DownloadStartingEventHandler::create(Box::new(move |_, _| {
                    guard.set(true);
                    Ok(())
                })),
                &mut token,
            )?;
            web.cast::<ICoreWebView2_8>()?
                .add_IsDocumentPlayingAudioChanged(
                    &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(
                        move |source, _| {
                            if let Some(source) = source {
                                let mut audio = BOOL(0);
                                source
                                    .cast::<ICoreWebView2_8>()?
                                    .IsDocumentPlayingAudio(&mut audio)?;
                                queue(h, Event::Audio(id, audio.as_bool()));
                            }
                            Ok(())
                        },
                    )),
                    &mut token,
                )?;
            web.cast::<ICoreWebView2_15>()?.add_FaviconChanged(
                &FaviconChangedEventHandler::create(Box::new(move |sender, _| {
                    if let Some(sender) = sender {
                        let _ = sender.cast::<ICoreWebView2_15>()?.GetFavicon(
                            COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG,
                            &GetFaviconCompletedHandler::create(Box::new(move |result, stream| {
                                if result.is_ok() {
                                    if let Some(stream) = stream {
                                        use base64::Engine;
                                        let mut bytes = vec![0u8; 65536];
                                        let mut size = 0;
                                        if stream
                                            .Read(
                                                bytes.as_mut_ptr().cast(),
                                                bytes.len() as u32,
                                                Some(&mut size),
                                            )
                                            .is_ok()
                                            && size > 8
                                            && size < 65536
                                        {
                                            bytes.truncate(size as usize);
                                            queue(
                                                h,
                                                Event::Icon(
                                                    id,
                                                    base64::engine::general_purpose::STANDARD
                                                        .encode(bytes),
                                                ),
                                            );
                                        }
                                    }
                                }
                                Ok(())
                            })),
                        );
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            web.add_ProcessFailed(
                &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                    if let Some(a) = args {
                        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED;
                        a.ProcessFailedKind(&mut kind)?;
                        if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
                            queue(h, Event::RendererGone(id));
                            return Ok(());
                        }
                    }
                    queue(
                        h,
                        Event::Notice("A web process stopped. Reload the tab or restart Vale."),
                    );
                    Ok(())
                })),
                &mut token,
            )?;
            settings.SetAreHostObjectsAllowed(false)?;
            ctrl.add_GotFocus(
                &FocusChangedEventHandler::create(Box::new(move |_, _| {
                    queue(h, Event::PageFocus);
                    Ok(())
                })),
                &mut token,
            )?;
            web.add_NavigationCompleted(
                &NavigationCompletedEventHandler::create(Box::new(move |_, a| {
                    let mut ok = BOOL(0);
                    if let Some(a) = a {
                        a.IsSuccess(&mut ok)?;
                    }
                    queue(h, Event::Update(id, Some(ok.as_bool())));
                    Ok(())
                })),
                &mut token,
            )?;
            web.add_HistoryChanged(
                &HistoryChangedEventHandler::create(Box::new(move |_, _| {
                    queue(h, Event::Update(id, None));
                    Ok(())
                })),
                &mut token,
            )?;
            web.add_SourceChanged(
                &SourceChangedEventHandler::create(Box::new(move |_, _| {
                    queue(h, Event::Update(id, None));
                    Ok(())
                })),
                &mut token,
            )?;
            web.add_DocumentTitleChanged(
                &DocumentTitleChangedEventHandler::create(Box::new(move |_, _| {
                    queue(h, Event::Update(id, None));
                    Ok(())
                })),
                &mut token,
            )?;
            ctrl.add_ZoomFactorChanged(
                &ZoomFactorChangedEventHandler::create(Box::new(move |_, _| {
                    queue(h, Event::Zoom(id));
                    Ok(())
                })),
                &mut token,
            )?;
        }
        let internal_navigation = Rc::new(Cell::new(false));
        let pending = internal_navigation.clone();
        web.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, a| {
                if let Some(a) = a {
                    let mut raw = PWSTR::null();
                    a.Uri(&mut raw)?;
                    let uri = take_pwstr(raw);
                    if id == 0 {
                        // NavigateToString can surface its initial navigation as a
                        // data URI. Only the host can arm a single internal load.
                        let internal = pending.replace(false)
                            && (uri == "about:blank" || uri.starts_with("data:text/html"));
                        a.SetCancel(!internal)?;
                    } else if web_url(&uri).is_none() {
                        a.SetCancel(true)?;
                    } else {
                        queue(h, Event::Loading(id));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    a.SetHandled(true)?;
                    let mut user = BOOL(0);
                    a.IsUserInitiated(&mut user)?;
                    if id != 0 && user.as_bool() {
                        let mut raw = PWSTR::null();
                        a.Uri(&mut raw)?;
                        if let Some(url) = web_url(&take_pwstr(raw)) {
                            queue(h, Event::Command(json!({"cmd":"open","text":url})));
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        Ok(Self {
            internal_navigation,
            visible: false,
            muted: false,
            blocked: Default::default(),
            ctrl,
            web,
            used: Instant::now(),
            protected,
        })
    }
    pub unsafe fn load_shell(&self, welcome: bool) -> Result<()> {
        let html = if welcome { WELCOME } else { SHELL };
        self.internal_navigation.set(true);
        if let Err(error) = self.web.NavigateToString(&HSTRING::from(html)) {
            self.internal_navigation.set(false);
            return Err(format!("Loading the internal document failed: {error}").into());
        }
        Ok(())
    }
    pub unsafe fn focus(&self) {
        let _ = self
            .ctrl
            .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
    }
    pub unsafe fn send(&self, data: &Value) -> Result<()> {
        self.web
            .PostWebMessageAsJson(&HSTRING::from(data.to_string()))?;
        Ok(())
    }
    pub unsafe fn update(&self, b: &mut Browser, id: u64, done: Option<bool>) -> Result<()> {
        let (mut uri, mut title) = (PWSTR::null(), PWSTR::null());
        let (mut back, mut forward) = (BOOL(0), BOOL(0));
        self.web.Source(&mut uri)?;
        let url = take_pwstr(uri);
        self.web.DocumentTitle(&mut title)?;
        let title = take_pwstr(title);
        self.web.CanGoBack(&mut back)?;
        self.web.CanGoForward(&mut forward)?;
        b.update(id, &url, &title, back.as_bool(), forward.as_bool(), done);
        Ok(())
    }
}
