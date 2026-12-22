//! Windows-only integration with an actual installed Evergreen WebView2.
//! No external URLs. The extension and two HTTP responses live in a temp profile.
use super::*;
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

unsafe fn until<T>(mut accept: impl FnMut(Event) -> Option<T>) -> Result<T> {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        while let Some(event) = EVENTS.with_borrow_mut(|q| q.pop_front()) {
            if let Event::Reply(v) = &event {
                if let Some(err) = v["extensionError"]
                    .as_str()
                    .or_else(|| v["cookieError"].as_str())
                {
                    return Err(err.into());
                }
            }
            if let Some(value) = accept(event) {
                return Ok(value);
            }
        }
        if Instant::now() > deadline {
            return Err("Timed out waiting for WebView2".into());
        }
        let mut msg = MSG::default();
        if PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        } else {
            std::thread::sleep(Duration::from_millis(4));
        }
    }
}
unsafe fn list(h: HWND, p: &ICoreWebView2Profile) -> Result<Vec<Value>> {
    extensions::apply(h, p, &json!({"cmd":"extensions"}), None)?;
    until(|e| {
        if let Event::Reply(data) = e {
            data["extensions"].as_array().cloned()
        } else {
            None
        }
    })
}
unsafe fn completed() -> Result<()> {
    until(|e| matches!(e,Event::Command(ref data) if data["cmd"]=="extensions").then_some(()))
}

#[test]
#[ignore = "requires an installed Windows WebView2 runtime"]
fn native_extensions_and_filter() -> Result<()> {
    let root = std::env::temp_dir().join(format!(
        "vale-native-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis()
    ));
    let folder = root.join("fixture");
    fs::create_dir_all(&folder)?;
    fs::write(
        folder.join("manifest.json"),
        r#"{"manifest_version":3,"name":"Vale local test","version":"1.0","content_scripts":[{"matches":["http://127.0.0.1/*"],"js":["test.js"],"run_at":"document_end"}]}"#,
    )?;
    fs::write(folder.join("test.js"), "document.title += ' MV3'")?;
    assert_eq!(
        manifest::review(&folder)?.summary["access"][0],
        "http://127.0.0.1/*"
    );
    let fixture = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/", fixture.local_addr()?);
    let port = fixture.local_addr()?.port();
    fixture.set_nonblocking(true)?;
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    let server = std::thread::spawn(move || {
        let start = Instant::now();
        while !stopped.load(Ordering::Relaxed) && start.elapsed() < Duration::from_secs(180) {
            let Ok((mut stream, _)) = fixture.accept() else {
                std::thread::sleep(Duration::from_millis(4));
                continue;
            };
            let counter = counter.clone();
            std::thread::spawn(move || {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut raw = String::new();
                use std::io::BufRead;
                let mut reader = std::io::BufReader::new((&stream).take(16384));
                while let Ok(n) = reader.read_line(&mut raw) {
                    if n == 0 || raw.ends_with("\r\n\r\n") {
                        break;
                    }
                }
                let (mime, body) = if raw.starts_with("GET /ad.js") {
                    counter.fetch_add(1, Ordering::SeqCst);
                    ("application/javascript", "document.title='Allowed';".into())
                } else if raw.starts_with("GET /case") {
                    ("text/html",format!("<title>Blocked</title><link rel='icon' href='data:,'><script src='http://localhost:{port}/ad.js'></script><body>Test</body>"))
                } else {
                    ("text/plain", String::new())
                };
                let _=write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len());
            });
        }
    });
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let env = view::environment(&root.join("data"), true)?;
        let frame = Frame::new()?;
        let h = frame.hwnd;
        view::create(&env, &frame, false, 1)?;
        let ctrl = until(|event| {
            if let Event::Created(1, c) = event {
                Some(c)
            } else {
                None
            }
        })??;
        let v = View::attach(ctrl, h, 1)?;
        let p = resources::profile(&v.web)?;
        let policy = filter::SharedPolicy::default();
        policy.borrow_mut().enabled = true;
        // Only this test adds a localhost rule. No external ad host is contacted.
        policy.borrow_mut().rules.insert("localhost".into());
        filter::attach(&v.web, &env, policy.clone(), v.blocked.clone())?;
        let (_, bounds) = frame.layout(false)?;
        v.ctrl.SetBounds(bounds)?;
        v.ctrl.SetIsVisible(true)?;
        let _ = ShowWindow(h, SW_SHOW);
        let navigate = |n: u32, expected: &str, requests: usize, blocked: u32| -> Result<()> {
            v.web.Navigate(&HSTRING::from(format!("{url}case{n}")))?;
            until(|event| matches!(event, Event::Update(1, Some(true))).then_some(()))?;
            let mut raw = PWSTR::null();
            v.web.DocumentTitle(&mut raw)?;
            let title = take_pwstr(raw);
            println!(
                "Navigation {n}: {title}, {} requests, {} blocked",
                hits.load(Ordering::SeqCst),
                v.blocked.get()
            );
            assert_eq!(title, expected, "navigation {n}");
            assert_eq!(
                hits.load(Ordering::SeqCst),
                requests,
                "network requests, navigation {n}"
            );
            assert_eq!(v.blocked.get(), blocked, "blocked counter, navigation {n}");
            Ok(())
        };
        let set_policy = |enabled: bool, allowed: bool, rule: bool| -> Result<()> {
            let mut next = vale_browser::protection::Policy {
                enabled,
                ..Default::default()
            };
            if allowed {
                next.allowed.insert("127.0.0.1".into());
            }
            if rule {
                next.rules.insert("localhost".into());
            }
            filter::update(&v.web, &policy.borrow(), &next)?;
            policy.replace(next);
            Ok(())
        };
        extensions::apply(h, &p, &json!({}), Some(folder))?;
        completed()?;
        let entry = list(h, &p)?
            .into_iter()
            .find(|x| x["name"] == "Vale local test")
            .ok_or("Extension missing")?;
        let id = &entry["id"];
        for enabled in [false, true] {
            extensions::apply(
                h,
                &p,
                &json!({"cmd":"toggleExtension","text":id,"enabled":enabled}),
                None,
            )?;
            completed()?;
            assert!(list(h, &p)?
                .iter()
                .any(|x| &x["id"] == id && x["enabled"] == enabled));
            if !enabled {
                navigate(1, "Blocked", 0, 1)?;
            }
        }
        navigate(2, "Blocked MV3", 0, 2)?;
        set_policy(false, false, true)?;
        navigate(3, "Allowed MV3", 1, 2)?;
        set_policy(true, true, true)?;
        navigate(4, "Allowed MV3", 2, 2)?;
        set_policy(true, false, true)?;
        navigate(5, "Blocked MV3", 2, 3)?;
        set_policy(true, false, false)?;
        navigate(6, "Allowed MV3", 3, 3)?;
        extensions::apply(h, &p, &json!({"cmd":"removeExtension","text":id}), None)?;
        completed()?;
        assert!(list(h, &p)?.iter().all(|x| &x["id"] != id));
        navigate(7, "Allowed", 4, 3)?;
        stop.store(true, Ordering::Relaxed);
        server.join().unwrap();
        drop(p);
        drop(v);
        drop(env);
        DestroyWindow(h)?;
        CoUninitialize();
    }
    let _ = fs::remove_dir_all(root);
    Ok(())
}

#[test]
#[ignore = "requires an installed Windows WebView2 runtime"]
fn native_cookie_removal() -> Result<()> {
    let root = std::env::temp_dir().join(format!(
        "vale-cookie-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis()
    ));
    fs::create_dir_all(&root)?;
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let env = view::environment(&root.join("data"), true)?;
        let frame = Frame::new()?;
        let h = frame.hwnd;
        view::create(&env, &frame, false, 1)?;
        let ctrl = until(|event| {
            if let Event::Created(1, c) = event {
                Some(c)
            } else {
                None
            }
        })??;
        let v = View::attach(ctrl, h, 1)?;
        // Ensure domain-level clearing leaves other domains untouched and never
        // discloses cookie values to the shell.
        let store = v.web.cast::<ICoreWebView2_2>()?.CookieManager()?;
        for domain in ["one.example.org", "two.example.org"] {
            let cookie = store.CreateCookie(
                w!("vale"),
                w!("private-value"),
                &HSTRING::from(domain),
                w!("/"),
            )?;
            store.AddOrUpdateCookie(&cookie)?;
        }
        let domains = || -> Result<Value> {
            resources::cookies(h, &v.web, None)?;
            until(|event| {
                if let Event::Reply(data) = event {
                    if data["cookieDomains"].is_object() {
                        return Some(data["cookieDomains"].clone());
                    }
                }
                None
            })
        };
        let before = domains()?;
        assert_eq!(before.as_object().unwrap().len(), 2);
        assert!(!before.to_string().contains("private-value"));
        let key = before
            .as_object()
            .unwrap()
            .keys()
            .find(|d| d.ends_with("one.example.org"))
            .unwrap()
            .clone();
        resources::cookies(h, &v.web, Some(key.clone()))?;
        until(|event| {
            matches!(event,Event::Command(ref d) if d["cmd"]=="cookieList").then_some(())
        })?;
        // Deletion and enumeration are separate IPC operations. Confirm that
        // the backing store converges and the other domain remains present.
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut after = domains()?;
        while after.get(&key).is_some() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(40));
            after = domains()?;
        }
        let mut expected = before.clone();
        expected.as_object_mut().unwrap().remove(&key);
        assert_eq!(after, expected, "Exact-domain cookie removal");
        drop(store);
        drop(v);
        drop(env);
        DestroyWindow(h)?;
        CoUninitialize();
    }
    let _ = fs::remove_dir_all(root);
    Ok(())
}

/// Compare the commit-to-paint path in the same environment, with and without
/// time to prepare a blank controller. No external pages or automation ports.
#[test]
#[ignore = "requires an installed Windows WebView2 runtime"]
fn native_typed_navigation() -> Result<()> {
    let root = std::env::temp_dir().join(format!(
        "vale-type-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis()
    ));
    fs::create_dir_all(&root)?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/", listener.local_addr()?);
    listener.set_nonblocking(true)?;
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = requests.clone();
    let server = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(90);
        while counter.load(Ordering::SeqCst) < 11 && Instant::now() < deadline {
            let Ok((mut stream, _)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(2));
                continue;
            };
            let count = counter.clone();
            std::thread::spawn(move || {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0; 4096];
                let Ok(n) = stream.read(&mut buf) else { return };
                if !buf[..n].starts_with(b"GET /typed") {
                    return;
                }
                count.fetch_add(1, Ordering::SeqCst);
                let body="<title>Loading</title><link rel=icon href=data:,><main>Vale</main><script>requestAnimationFrame(()=>requestAnimationFrame(()=>document.title='Painted'))</script>";
                let _=write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len());
            });
        }
    });
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let mut app = App {
            frame: Frame::new()?,
            first: false,
            policy: Default::default(),
            service: None,
            deferred: vec![],
            review: None,
            env: view::environment(&root.join("web"), true)?,
            b: Browser::new(Profile::default(), false),
            profile: root.join("profile.json"),
            shell: None,
            pages: HashMap::new(),
            pending: HashSet::new(),
            prepared: None,
            ready: true,
            saved: vec![],
            persona: "Default".into(),
            secondary: false,
        };
        app.sync_policy()?;
        let h = app.frame.hwnd;
        let _ = ShowWindow(h, SW_SHOW);
        // Exclude one initial renderer launch, then alternate paired trials.
        for n in 0..11 {
            if n > 0 {
                app.command(json!({"cmd":"new"}))?;
            }
            let active = app.b.active;
            let prepared = matches!(n, 1 | 4 | 5 | 8 | 9);
            let created = || {
                until(|event| match event {
                    Event::Created(id, _) if id == active => Some(event),
                    _ => None,
                })
            };
            if prepared {
                app.command(json!({"cmd":"preparePage"}))?;
                app.handle(created()?)?;
                assert!(app.prepared.is_some());
            }
            assert_eq!(requests.load(Ordering::SeqCst), n);
            let start = Instant::now();
            app.command(json!({"cmd":"go","text":format!("{url}typed{n}")}))?;
            app.handle(created()?)?;
            assert!(app.prepared.is_none());
            let page = &app.pages[&active];
            until(|event| {
                if matches!(event,Event::Update(id,_) if id==active) {
                    let mut title = PWSTR::null();
                    if page.web.DocumentTitle(&mut title).is_ok() && take_pwstr(title) == "Painted"
                    {
                        return Some(());
                    }
                }
                None
            })?;
            println!(
                "Typed navigation {n} prepared={prepared} elapsed_us={}",
                start.elapsed().as_micros()
            );
            assert_eq!(requests.load(Ordering::SeqCst), n + 1);
            if n == 10 {
                let m = resources::memory(&app.env)?;
                assert!(m.host > 0 && m.total > m.host && m.count > 1 && m.count <= m.expected);
                println!(
                    "Performance sample host={} total={} processes={}/{}",
                    m.host, m.total, m.count, m.expected
                );
            }
            app.pages.clear();
        }
        server.join().unwrap();
        drop(app);
        DestroyWindow(h)?;
        CoUninitialize();
    }
    let _ = fs::remove_dir_all(root);
    Ok(())
}
