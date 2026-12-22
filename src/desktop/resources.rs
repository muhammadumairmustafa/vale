//! WebView2 page lifecycle and process-wide memory measurements.
use super::*;
use windows::Win32::System::{ProcessStatus::*, Threading::*};

/// Returns summed process working sets in bytes. Shared pages may be counted
/// more than once. Never attribute a shared renderer to a particular tab.
pub unsafe fn memory(env: &ICoreWebView2Environment) -> Result<(u64, usize)> {
    let infos = env.cast::<ICoreWebView2Environment8>()?.GetProcessInfos()?;
    let mut n = 0;
    infos.Count(&mut n)?;
    let mut ids = HashSet::from([std::process::id()]);
    for i in 0..n {
        let mut pid = 0;
        infos.GetValueAtIndex(i)?.ProcessId(&mut pid)?;
        if pid > 0 {
            ids.insert(pid as u32);
        }
    }
    let mut bytes = 0;
    let mut seen = 0;
    for id in ids {
        if let Ok(proc) = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, id) {
            let mut counters = PROCESS_MEMORY_COUNTERS::default();
            let size = std::mem::size_of_val(&counters) as u32;
            counters.cb = size;
            if GetProcessMemoryInfo(proc, &mut counters, size).is_ok() {
                bytes += counters.WorkingSetSize as u64;
                seen += 1;
            }
            let _ = CloseHandle(proc);
        }
    }
    Ok((bytes, seen))
}
pub unsafe fn profile(web: &ICoreWebView2) -> Result<ICoreWebView2Profile> {
    Ok(web.cast::<ICoreWebView2_13>()?.Profile()?)
}
pub unsafe fn preferences(web: &ICoreWebView2, p: &Profile) -> Result<()> {
    profile(web)?
        .cast::<ICoreWebView2Profile3>()?
        .SetPreferredTrackingPreventionLevel(match p.tracking.as_str() {
            "strict" => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_STRICT,
            "basic" => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BASIC,
            _ => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BALANCED,
        })?;
    Ok(())
}
pub unsafe fn clear(h: HWND, web: &ICoreWebView2, kind: &str) -> Result<()> {
    let p = profile(web)?.cast::<ICoreWebView2Profile2>()?;
    let handler = ClearBrowsingDataCompletedHandler::create(Box::new(move |result| {
        queue(
            h,
            Event::Notice(if result.is_ok() {
                "Browsing data cleared."
            } else {
                "Could not clear browsing data."
            }),
        );
        Ok(())
    }));
    match kind {
        "permissions" => {
            p.ClearBrowsingData(COREWEBVIEW2_BROWSING_DATA_KINDS_SETTINGS, &handler)?
        }
        "cache" => p.ClearBrowsingData(COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE, &handler)?,
        "cookies" => p.ClearBrowsingData(COREWEBVIEW2_BROWSING_DATA_KINDS_COOKIES, &handler)?,
        "all" => p.ClearBrowsingDataAll(&handler)?,
        _ => {}
    }
    Ok(())
}
impl App {
    pub unsafe fn sleep_background(&mut self, manual: bool) -> Result<()> {
        let h = self.frame.hwnd;
        let limit = self.b.profile.limit;
        let pressure = limit > 0 && memory(&self.env)?.0 / 1048576 > limit;
        let mut power = windows::Win32::System::Power::SYSTEM_POWER_STATUS::default();
        let battery = self.b.profile.battery
            && windows::Win32::System::Power::GetSystemPowerStatus(&mut power).is_ok()
            && power.ACLineStatus == 0;
        let mut requested = 0;
        for t in &self.b.tabs {
            let Some(v) = self.pages.get(&t.id) else {
                continue;
            };
            if t.id == self.b.active
                || t.loading
                || t.audio
                || t.pinned
                || t.suspended
                || v.protected.get()
            {
                continue;
            }
            let expired = self.b.profile.timeout != 0
                && v.used.elapsed().as_secs() >= self.b.profile.timeout * 60;
            if !(manual || pressure || expired || (battery && v.used.elapsed().as_secs() >= 300)) {
                continue;
            }
            let id = t.id;
            let engine = v.web.cast::<ICoreWebView2_3>()?;
            engine.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(
                move |result, ok| {
                    if result.is_ok() && ok {
                        queue(h, Event::Suspended(id));
                    }
                    Ok(())
                },
            )))?;
            requested += 1;
        }
        if manual && requested == 0 {
            self.send(json!({"error":"No idle background tabs are eligible."}))?;
        }
        Ok(())
    }
}

/// Aggregate metadata only. Never read cookie values into the host or the shell.
pub unsafe fn cookies(h: HWND, web: &ICoreWebView2, remove: Option<String>) -> Result<()> {
    let manager = web.cast::<ICoreWebView2_2>()?.CookieManager()?;
    let store = manager.clone();
    manager.GetCookies(
        w!(""),
        &GetCookiesCompletedHandler::create(Box::new(move |result, list| {
            let operation = || -> windows::core::Result<()> {
                result?;
                let list = list.ok_or_else(|| windows::core::Error::from(E_POINTER))?;
                let mut count = 0;
                list.Count(&mut count)?;
                let mut domains = std::collections::BTreeMap::<String, u32>::new();
                for i in 0..count {
                    let cookie = list.GetValueAtIndex(i)?;
                    let mut raw = PWSTR::null();
                    cookie.Domain(&mut raw)?;
                    let domain = take_pwstr(raw);
                    if remove.as_ref() == Some(&domain) {
                        // Delete by the exact stored tuple. Reconstructing a cookie via
                        // DeleteCookie can fail to match host-only session cookies.
                        cookie.Name(&mut raw)?;
                        let name = take_pwstr(raw);
                        cookie.Path(&mut raw)?;
                        let path = take_pwstr(raw);
                        store.DeleteCookiesWithDomainAndPath(
                            &HSTRING::from(name),
                            &HSTRING::from(domain),
                            &HSTRING::from(path),
                        )?;
                    } else {
                        *domains.entry(domain).or_default() += 1;
                    }
                }
                if remove.is_some() {
                    queue(h, Event::Command(json!({"cmd":"cookieList"})));
                } else {
                    queue(h, Event::Reply(json!({"cookieDomains":domains})));
                }
                Ok(())
            };
            if let Err(e) = operation() {
                queue(h, Event::Reply(json!({"cookieError":e.to_string()})));
            }
            Ok(())
        })),
    )?;
    Ok(())
}
