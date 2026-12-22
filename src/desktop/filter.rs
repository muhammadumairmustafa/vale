use super::*;
use std::{cell::Cell, rc::Rc};
use vale_browser::protection::{host, Policy, NETWORKS};

pub type SharedPolicy = Rc<RefCell<Policy>>;
pub unsafe fn attach(
    web: &ICoreWebView2,
    env: &ICoreWebView2Environment,
    policy: SharedPolicy,
    count: Rc<Cell<u32>>,
) -> Result<()> {
    update(web, &Policy::default(), &policy.borrow())?;
    let env = env.clone();
    let mut token = 0;
    web.add_WebResourceRequested(
        &WebResourceRequestedEventHandler::create(Box::new(move |sender, args| {
            let (Some(page), Some(a)) = (sender, args) else {
                return Ok(());
            };
            if !policy.borrow().enabled {
                return Ok(());
            }
            let mut kind = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
            a.ResourceContext(&mut kind)?;
            if kind == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT {
                return Ok(());
            }
            let mut raw = PWSTR::null();
            page.Source(&mut raw)?;
            let site = host(&take_pwstr(raw)).unwrap_or_default();
            a.Request()?.Uri(&mut raw)?;
            let url = take_pwstr(raw);
            if policy.borrow().blocks(&site, &url) {
                let response = env.CreateWebResourceResponse(
                    None,
                    204,
                    w!("No Content"),
                    w!("Cache-Control: no-store\r\n"),
                )?;
                a.SetResponse(&response)?;
                count.set(count.get().saturating_add(1));
            }
            Ok(())
        })),
        &mut token,
    )?;
    Ok(())
}

// Register only active rules. Turning blocking off unregisters every pattern. Avoid intercepting every request in Rust.
pub unsafe fn update(web: &ICoreWebView2, old: &Policy, new: &Policy) -> Result<()> {
    let engine = web.cast::<ICoreWebView2_22>()?;
    let domains = |policy: &Policy| {
        let mut set = std::collections::BTreeSet::new();
        if policy.enabled {
            set.extend(NETWORKS.iter().map(|s| s.to_string()));
            set.extend(policy.rules.iter().cloned());
        }
        set
    };
    let before = domains(old);
    let after = domains(new);
    for domain in after.difference(&before) {
        engine.AddWebResourceRequestedFilterWithRequestSourceKinds(
            &HSTRING::from(format!("*://*{domain}*")),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
        )?;
    }
    for domain in before.difference(&after) {
        engine.RemoveWebResourceRequestedFilterWithRequestSourceKinds(
            &HSTRING::from(format!("*://*{domain}*")),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
        )?;
    }
    Ok(())
}
