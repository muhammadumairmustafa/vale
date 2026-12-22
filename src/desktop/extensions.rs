//! Extensions are installed only on the site profile, never on ValeControls.
//! WebView2 owns the extension registry and loads from the selected directory.
use super::*;
use windows::Win32::UI::Shell::*;

pub unsafe fn select_folder(h: HWND) -> Result<Option<PathBuf>> {
    let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
    dialog
        .SetOptions(FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR)?;
    dialog.SetTitle(w!("Select an unpacked extension folder"))?;
    if let Err(err) = dialog.Show(Some(h)) {
        if err.code() == windows::core::HRESULT::from_win32(ERROR_CANCELLED.0) {
            return Ok(None);
        }
        return Err(err.into());
    }
    Ok(Some(PathBuf::from(take_pwstr(
        dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?,
    ))))
}

fn done(h: HWND, result: windows::core::Result<()>) {
    if let Err(error) = result {
        queue(h, Event::Reply(json!({"extensionError":error.to_string()})));
    } else {
        queue(h, Event::Command(json!({"cmd":"extensions"})));
    }
}
pub unsafe fn apply(
    h: HWND,
    profile: &ICoreWebView2Profile,
    data: &Value,
    approved: Option<PathBuf>,
) -> Result<()> {
    let manager: ICoreWebView2Profile7 = profile.cast()?;
    if let Some(dir) = approved {
        manager.AddBrowserExtension(
            &HSTRING::from(dir.as_os_str()),
            &ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |result, _| {
                done(h, result);
                Ok(())
            })),
        )?;
        return Ok(());
    }
    let id = data["text"].as_str().unwrap_or("").to_owned();
    let cmd = data["cmd"].as_str().unwrap_or("").to_owned();
    let enabled = data["enabled"] == true;
    manager.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(
        Box::new(move |result, list| {
            let operation = || -> windows::core::Result<()> {
                result?;
                let list = list.ok_or_else(|| windows::core::Error::from(E_POINTER))?;
                let mut n = 0;
                list.Count(&mut n)?;
                let mut rows = vec![];
                for i in 0..n {
                    let ext = list.GetValueAtIndex(i)?;
                    let mut raw = PWSTR::null();
                    ext.Id(&mut raw)?;
                    let key = take_pwstr(raw);
                    if key == id && cmd == "toggleExtension" {
                        ext.Enable(
                            enabled,
                            &BrowserExtensionEnableCompletedHandler::create(Box::new(
                                move |result| {
                                    done(h, result);
                                    Ok(())
                                },
                            )),
                        )?;
                        return Ok(());
                    }
                    if key == id && cmd == "removeExtension" {
                        ext.Remove(&BrowserExtensionRemoveCompletedHandler::create(Box::new(
                            move |result| {
                                done(h, result);
                                Ok(())
                            },
                        )))?;
                        return Ok(());
                    }
                    ext.Name(&mut raw)?;
                    let name = take_pwstr(raw);
                    let mut on = BOOL(0);
                    ext.IsEnabled(&mut on)?;
                    rows.push(json!({"id":key,"name":name,"enabled":on.as_bool()}));
                }
                if cmd == "toggleExtension" || cmd == "removeExtension" {
                    queue(h, Event::Reply(json!({"extensionError":"Extension no longer installed. Refresh the list."})));
                } else {
                    queue(h, Event::Reply(json!({"extensions":rows})));
                }
                Ok(())
            };
            if let Err(e) = operation() {
                done(h, Err(e));
            }
            Ok(())
        }),
    ))?;
    Ok(())
}

pub unsafe fn permissions(h: HWND, profile: &ICoreWebView2Profile, data: &Value) -> Result<()> {
    let manager: ICoreWebView2Profile4 = profile.cast()?;
    if data["cmd"] == "resetSite" {
        let Some(site) = data["text"].as_str().and_then(web_url) else {
            return Err("Missing site".into());
        };
        let origin = url::Url::parse(&site)?.origin().ascii_serialization();
        let kind =
            COREWEBVIEW2_PERMISSION_KIND(data["kind"].as_i64().ok_or("Missing permission")? as i32);
        manager.SetPermissionState(
            kind,
            &HSTRING::from(origin),
            COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
            &SetPermissionStateCompletedHandler::create(Box::new(move |result| {
                if result.is_err() {
                    queue(h, Event::Notice("Unable to reset permission."));
                }
                queue(h, Event::Command(json!({"cmd":"siteList"})));
                Ok(())
            })),
        )?;
        return Ok(());
    }
    manager.GetNonDefaultPermissionSettings(&GetNonDefaultPermissionSettingsCompletedHandler::create(Box::new(move|result,list|{
        if result.is_err(){queue(h,Event::Notice("Cannot read site permissions."));return Ok(())}
        let mut rows=vec![];
        if let Some(list)=list{
            let mut n=0; list.Count(&mut n)?;
            for i in 0..n{
                let setting=list.GetValueAtIndex(i)?;
                let mut raw=PWSTR::null();setting.PermissionOrigin(&mut raw)?;
                let origin=take_pwstr(raw);
                if web_url(&origin).is_none(){continue}
                let mut kind=COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION;
                let mut state=COREWEBVIEW2_PERMISSION_STATE_DEFAULT;
                setting.PermissionKind(&mut kind)?;setting.PermissionState(&mut state)?;
                let label=match kind{
                    COREWEBVIEW2_PERMISSION_KIND_CAMERA=>"Camera",
                    COREWEBVIEW2_PERMISSION_KIND_MICROPHONE=>"Microphone",
                    COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION=>"Location",
                    COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS=>"Notifications",
                    COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ=>"Clipboard",
                    COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY=>"Autoplay",
                    COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS=>"Downloads",
                    _=>"Site permission",
                };
                rows.push(json!({"origin":origin,"kind":kind.0,"label":label,"allowed":state==COREWEBVIEW2_PERMISSION_STATE_ALLOW}));
            }
        }
        queue(h,Event::Reply(json!({"sites":rows})));Ok(())
    })))?;
    Ok(())
}
