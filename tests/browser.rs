use serde_json::json;
use vale_browser::{resolve, web_url, Browser, Effect, Profile};
fn browser() -> Browser {
    Browser::new(Profile::default(), false)
}
#[test]
fn routing() {
    for (input, want) in [
        ("example.org", "https://example.org/"),
        ("localhost:8080/path", "http://localhost:8080/path"),
        ("[::1]:8080", "http://[::1]:8080/"),
        ("127.0.0.1:3000", "http://127.0.0.1:3000/"),
        ("https://example.org/a b", "https://example.org/a%20b"),
        ("bücher.example", "https://xn--bcher-kva.example/"),
        ("x + y&z", "https://www.google.com/search?q=x+%2B+y%26z"),
    ] {
        assert_eq!(resolve(input, "Google").as_deref(), Some(want), "{input}");
    }
    assert!(resolve("web testing", "DuckDuckGo")
        .unwrap()
        .starts_with("https://duckduckgo.com/"));
}
#[test]
fn rejects_non_web_navigation() {
    for s in [
        "javascript:alert(1)",
        "file:///C:/test",
        "data:text/html,test",
        "mailto:x@y.com",
        "https://user:pwd@example.com",
        "//example.com",
        "about:blank",
        "https://",
        "blob:https://test.com/id",
        "  ",
        "ms-settings:privacy",
    ] {
        assert_eq!(resolve(s, "Google"), None, "{s}");
        assert_eq!(web_url(s), None, "{s}");
    }
}
#[test]
fn reopening_and_reordering() {
    let mut b = browser();
    b.act(&json!({"cmd":"go","text":"rust-lang.org"}));
    b.act(&json!({"cmd":"new"}));
    b.act(&json!({"cmd":"move","id":2,"to":0}));
    assert_eq!(b.index(), 0);
    b.act(&json!({"cmd":"close","id":1}));
    assert_eq!(b.active, 2);
    b.act(&json!({"cmd":"reopen"}));
    assert_eq!(b.current().link.url, "https://rust-lang.org/");
    let id = b.active;
    b.act(&json!({"cmd":"pin"}));
    assert_eq!(b.tabs[0].id, id);
    b.act(&json!({"cmd":"close","id":123}));
    assert_eq!(b.active, id);
    b.act(&json!({"cmd":"close"}));
    assert_eq!(b.act(&json!({"cmd":"close"})), Effect::Quit);
}
#[test]
fn restore_is_lazy() {
    let mut b = browser();
    b.act(&json!({"cmd":"restore"}));
    for i in 0..100 {
        b.act(&json!({"cmd":"open","text":format!("example.org/{i}")}));
    }
    b.act(&json!({"cmd":"group","text":"blue"}));
    let mut restored = Browser::new(b.snapshot(), false);
    assert_eq!(restored.tabs.len(), 101);
    assert_eq!(restored.tabs.iter().filter(|t| t.asleep).count(), 99);
    assert_eq!(restored.current().group, "blue");
    restored.act(&json!({"cmd":"switch","id":3}));
    assert!(!restored.current().asleep);
}
#[test]
fn private_session_has_no_saved_visits() {
    let mut b = browser();
    b.update(1, "https://a.example/", "Title", false, false, Some(true));
    b.act(&json!({"cmd":"restore"}));
    let mut p = Browser::new(b.snapshot(), true);
    assert!(p.current().link.url.is_empty());
    p.update(
        1,
        "https://private.example/",
        "Secret",
        false,
        false,
        Some(true),
    );
    assert!(p.profile.history.is_empty());
    assert!(p.profile.visits.is_empty());
    assert!(p.snapshot().session.is_empty());
}
#[test]
fn history_has_a_bound_and_clear_removes_counts() {
    let mut b = browser();
    for i in 0..650 {
        b.update(
            1,
            &format!("https://test.example/{i}"),
            "test",
            true,
            false,
            Some(true),
        );
    }
    assert_eq!(
        (b.profile.history.len(), b.profile.visits.len()),
        (500, 500)
    );
    b.update(
        1,
        "https://test.example/649",
        "new",
        true,
        false,
        Some(true),
    );
    assert_eq!(b.profile.visits["https://test.example/649"], 2);
    b.act(&json!({"cmd":"clear"}));
    assert!(b.profile.history.is_empty() && b.profile.visits.is_empty());
}
#[test]
fn trusted_import_and_roundtrip() {
    let mut b = browser();
    let n = b.profile.bookmarks.len();
    b.act(&json!({"cmd":"import","items":[{"title":"a","url":"https://rust-lang.org"},{"url":"file:///C:/"},{"url":"https://rust-lang.org/"}]}));
    assert_eq!(b.profile.bookmarks.len(), n + 1);
    b.act(&json!({"cmd":"folder","text":"https://rust-lang.org/","name":"Dev"}));
    let bytes = serde_json::to_vec(&b.snapshot()).unwrap();
    let profile: Profile = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(profile.folders["https://rust-lang.org/"], "Dev");
}
#[test]
fn tabs_are_independent_under_churn() {
    let mut b = browser();
    let mut seed = 123u64;
    for i in 0..10000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let cmd = [
            "new", "close", "close", "next", "prev", "pin", "move", "reopen",
        ][(seed >> 32) as usize % 8];
        let id = b.tabs[seed as usize % b.tabs.len()].id;
        b.act(&json!({"cmd":cmd,"id":id,"to":i%b.tabs.len()}));
        assert_eq!(b.current().id, b.active);
        assert!(b.tabs.windows(2).all(|ts| ts[0].pinned || !ts[1].pinned));
    }
}

#[test]
fn ad_rules_follow_exact_dns_boundaries() {
    use vale_browser::protection::{host, Policy, NETWORKS};
    let mut policy = Policy {
        enabled: true,
        ..Default::default()
    };
    for domain in NETWORKS {
        let u = format!("https://Ad.{domain}./script.js");
        assert!(policy.blocks("example.org", &u), "{domain}");
        assert!(!policy.blocks(domain, &u));
        assert!(!policy.blocks("example.org", &format!("https://not{domain}/")));
        assert!(!policy.blocks("example.org", &format!("https://{domain}.example.org/")));
    }
    assert_eq!(
        host("https://News.Example.org.:443/").as_deref(),
        Some("news.example.org")
    );
    assert!(!policy.blocks(
        "example.org",
        "https://cdn.example.org/a?redirect=doubleclick.net"
    ));
    policy.allowed.insert("news.example.org".into());
    assert!(!policy.blocks("news.example.org", "https://ad.doubleclick.net/a"));
    assert!(policy.blocks("example.org", "https://ad.doubleclick.net/a"));
    policy.enabled = false;
    assert!(!policy.blocks("example.org", "https://ad.doubleclick.net/a"));
}
#[test]
fn onboarding_and_per_site_filtering_survive_restart() {
    let mut b = browser();
    b.act(&json!({"cmd":"finishWelcome","appearance":"Dark","engine":"Bing","block":true,"saver":true,"restore":true}));
    b.act(&json!({"cmd":"go","text":"https://www.example.com/test"}));
    b.act(&json!({"cmd":"allowAds"}));
    let saved = serde_json::to_vec(&b.snapshot()).unwrap();
    let mut b = Browser::new(serde_json::from_slice(&saved).unwrap(), false);
    assert!(b.profile.welcomed && b.profile.dark && b.profile.adblock);
    assert_eq!(b.profile.timeout, 15);
    assert_eq!(b.profile.engine, "Bing");
    assert!(b.profile.allow_ads.contains("www.example.com"));
    b.act(&json!({"cmd":"unallow","text":"www.example.com"}));
    assert!(b.profile.allow_ads.is_empty());
    b.act(&json!({"cmd":"reset"}));
    assert!(b.profile.welcomed);
}
#[test]
fn onboarding_skip_preserves_existing_settings() {
    let mut b = browser();
    b.act(&json!({"cmd":"engine","text":"DuckDuckGo"}));
    b.act(&json!({"cmd":"finishWelcome","skip":true}));
    assert!(b.profile.welcomed);
    assert_eq!(b.profile.engine, "DuckDuckGo");
    let p: Profile = serde_json::from_value(json!({"dark":true})).unwrap();
    assert!(p.dark && p.adblock);
    assert!(!p.welcomed);
}

#[test]
fn extra_domain_rules_are_constrained() {
    let mut b = browser();
    for raw in [
        "*",
        "com",
        "https://example.com",
        "example.org/b",
        "user@site.org",
        "..org",
        "localhost",
        "example.org:80",
        "ads.*.net",
        "-ads.net",
    ] {
        assert_eq!(b.act(&json!({"cmd":"ruleAdd","text":raw})), Effect::Invalid);
    }
    b.act(&json!({"cmd":"ruleAdd","text":"CUSTOM.Example.org."}));
    assert!(b.profile.rules.contains("custom.example.org"));
    let policy = vale_browser::protection::Policy {
        enabled: true,
        rules: b.profile.rules.clone(),
        ..Default::default()
    };
    assert!(policy.blocks("example.org", "https://ads.custom.example.org/1"));
    assert!(!policy.blocks("custom.example.org", "https://ads.custom.example.org/1"));
    b.act(&json!({"cmd":"ruleDelete","text":"custom.example.org"}));
    assert!(b.profile.rules.is_empty());
}

#[test]
fn renderer_failure_is_local_and_retried_only_on_request() {
    let mut b = browser();
    b.act(&json!({"cmd":"go","text":"example.org"}));
    let id = b.active;
    b.act(&json!({"cmd":"new"}));
    b.renderer_failed(id);
    assert!(!b.current().crashed);
    b.act(&json!({"cmd":"switch","id":id}));
    assert!(b.current().crashed && !b.current().loading);
    assert_eq!(b.current().link.url, "https://example.org/");
    assert!(matches!(b.act(&json!({"cmd":"reload"})), Effect::Reload));
    assert!(!b.current().crashed);
    b.renderer_failed(id);
    b.act(&json!({"cmd":"go","text":"example.net"}));
    assert!(!b.current().crashed);
}

#[test]
fn manifest_review_catches_changes_beyond_permission_labels() {
    use std::fs;
    use vale_browser::manifest::review;
    let dir = std::env::temp_dir().join(format!("vale-review-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let manifest = dir.join("manifest.json");
    let mut m = json!({"name":"Demo","version":"1","manifest_version":3,"permissions":["storage"],"content_scripts":[{"matches":["https://example.org/*"],"js":["one.js"]}]});
    fs::write(&manifest, m.to_string()).unwrap();
    let first = review(&dir).unwrap();
    assert_eq!(
        first.summary["access"],
        json!(["https://example.org/*", "storage"])
    );
    m["content_scripts"][0]["js"][0] = json!("two.js");
    fs::write(&manifest, m.to_string()).unwrap();
    let second = review(&dir).unwrap();
    assert_eq!(first.summary, second.summary);
    assert_ne!(first, second);
    m["manifest_version"] = json!(2);
    fs::write(&manifest, m.to_string()).unwrap();
    assert!(review(&dir).is_err());
    fs::remove_file(manifest).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn dashboard_preferences_migrate_and_persist() {
    let old: Profile = serde_json::from_str(r#"{"wallpaper":"night","welcomed":true}"#).unwrap();
    assert!(old.clock && !old.dense && old.welcomed);
    let mut b = Browser::new(old, false);
    b.act(&json!({"cmd":"dense"}));
    b.act(&json!({"cmd":"clock"}));
    b.act(&json!({"cmd":"theme","text":"dusk"}));
    b.act(&json!({"cmd":"theme","text":"invalid"}));
    let saved = b.snapshot();
    assert_eq!(saved.wallpaper, "dusk");
    assert!(saved.dense && !saved.clock);
}

#[test]
fn spaces_restore_unique_pages_lazily_and_keep_private_windows_separate() {
    let mut b = browser();
    let save = json!({"cmd":"saveSpace","text":" Research "});
    assert_eq!(b.act(&save), Effect::Invalid);
    for url in ["one.example", "two.example", "one.example"] {
        b.act(&json!({"cmd":"open","text":url}));
    }
    assert_eq!(b.act(&save), Effect::None);
    assert_eq!(b.act(&save), Effect::Invalid);
    b.act(&json!({"cmd":"reset"}));
    assert_eq!(b.profile.spaces["Research"].len(), 2);
    let mut p: Profile =
        serde_json::from_str(&serde_json::to_string(&b.snapshot()).unwrap()).unwrap();
    p.restore = false;
    p.spaces
        .get_mut("Research")
        .unwrap()
        .push(vale_browser::Link {
            url: "javascript:no()".into(),
            title: "invalid".into(),
        });
    let mut private = Browser::new(p.clone(), true);
    private.act(&json!({"cmd":"go","text":"private.example"}));
    private.act(&save);
    assert!(private.profile.spaces.is_empty());
    let mut b = Browser::new(p, false);
    let open = json!({"cmd":"openSpace","text":"Research"});
    b.act(&open);
    b.act(&open);
    assert_eq!(b.tabs.len(), 3);
    assert_eq!(b.current().link.url, "https://one.example/");
    assert!(!b.current().asleep && b.tabs[2].asleep);
    b.act(&json!({"cmd":"switch","id":b.tabs[2].id}));
    assert!(!b.current().asleep);
    b.act(&json!({"cmd":"deleteSpace","text":"Research"}));
    assert!(b.profile.spaces.is_empty());
    assert_eq!(b.tabs.len(), 3);
}

#[test]
fn recently_closed_is_selectable_ephemeral_and_clearable() {
    let mut b = browser();
    for url in ["one.example", "two.example"] {
        b.act(&json!({"cmd":"open","text":url}));
        b.act(&json!({"cmd":"close"}));
    }
    b.act(&json!({"cmd":"reopen","index":1}));
    assert_eq!(b.current().link.url, "https://one.example/");
    assert_eq!(
        serde_json::to_value(&b).unwrap()["closed"][0]["url"],
        "https://two.example/"
    );
    assert!(serde_json::to_value(b.snapshot())
        .unwrap()
        .get("closed")
        .is_none());
    b.act(&json!({"cmd":"clear"}));
    b.act(&json!({"cmd":"reopen"}));
    assert_eq!(b.tabs.len(), 2);
}
