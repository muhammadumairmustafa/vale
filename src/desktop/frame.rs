//! A frameless Win32 host with two sibling child windows. The top window is
//! clipped to the toolbar and menu. The page below owns the rest of the input.
use super::*;

pub struct Frame {
    pub hwnd: HWND,
    pub shell: HWND,
    pub content: HWND,
    pub height: i32,
    pub popup: [i32; 4],
    pub full: Option<(RECT, bool)>,
}
impl Frame {
    pub unsafe fn center_welcome(&self) -> Result<()> {
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(
            MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST),
            &mut info,
        )
        .ok()?;
        let r = info.rcWork;
        let dpi = GetDpiForWindow(self.hwnd) as i32;
        let w = (920 * dpi / 96 + 8).min(r.right - r.left);
        let h = (582 * dpi / 96 + 8).min(r.bottom - r.top);
        SetWindowPos(
            self.hwnd,
            None,
            (r.left + r.right - w) / 2,
            (r.top + r.bottom - h) / 2,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )?;
        Ok(())
    }
    pub unsafe fn new() -> Result<Self> {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = WNDCLASSW {
            hInstance: instance,
            hIcon: LoadIconW(Some(instance), PCWSTR(std::ptr::without_provenance(1)))
                .unwrap_or_default(),
            lpfnWndProc: Some(proc),
            lpszClassName: w!("ValeFrame"),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0),
            ..Default::default()
        };
        RegisterClassW(&class);
        let hwnd = CreateWindowExW(
            Default::default(),
            class.lpszClassName,
            w!("Vale"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1250,
            820,
            None,
            None,
            Some(instance),
            None,
        )?;
        let child = || {
            CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                None,
                WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
                0,
                0,
                1,
                1,
                Some(hwnd),
                None,
                Some(instance),
                None,
            )
        };
        let content = child()?;
        let shell = child()?;
        Ok(Self {
            hwnd,
            shell,
            content,
            height: 122,
            popup: [0; 4],
            full: None,
        })
    }
    pub unsafe fn layout(&self, home: bool) -> Result<(RECT, RECT)> {
        let mut area = RECT::default();
        GetClientRect(self.hwnd, &mut area)?;
        let top = if self.full.is_some() && !home {
            0
        } else {
            self.height
        };
        let page = RECT {
            bottom: (area.bottom - top).max(1),
            ..area
        };
        SetWindowPos(
            self.content,
            Some(HWND_BOTTOM),
            0,
            top,
            page.right,
            page.bottom,
            SWP_NOACTIVATE,
        )?;
        SetWindowPos(
            self.shell,
            Some(HWND_TOP),
            0,
            0,
            area.right,
            area.bottom,
            SWP_NOACTIVATE,
        )?;
        let mask = CreateRectRgn(0, 0, area.right, if home { area.bottom } else { top });
        let [x, y, r, b] = self.popup;
        if !home && r > x && b > y && top > 0 {
            let d = (GetDpiForWindow(self.hwnd) * 29 / 96) as i32;
            let menu = CreateRoundRectRgn(x, y, r + 1, b + 1, d, d);
            CombineRgn(Some(mask), Some(mask), Some(menu), RGN_OR);
            let _ = DeleteObject(menu.into());
        }
        // SetWindowRgn takes ownership on success.
        if SetWindowRgn(self.shell, Some(mask), true) == 0 {
            let _ = DeleteObject(mask.into());
        }
        Ok((area, page))
    }
    pub unsafe fn fullscreen(&mut self) -> Result<()> {
        let h = self.hwnd;
        if let Some((r, max)) = self.full.take() {
            SetWindowLongPtrW(
                h,
                GWL_STYLE,
                (WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_VISIBLE).0 as isize,
            );
            SetWindowPos(
                h,
                None,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_FRAMECHANGED | SWP_NOZORDER,
            )?;
            if max {
                let _ = ShowWindow(h, SW_MAXIMIZE);
            }
        } else {
            let max = IsZoomed(h).as_bool();
            if max {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            let mut old = RECT::default();
            GetWindowRect(h, &mut old)?;
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info).ok()?;
            self.full = Some((old, max));
            let r = info.rcMonitor;
            SetWindowLongPtrW(
                h,
                GWL_STYLE,
                (WS_POPUP | WS_CLIPCHILDREN | WS_VISIBLE).0 as isize,
            );
            SetWindowPos(
                h,
                Some(HWND_TOP),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_FRAMECHANGED,
            )?;
        }
        Ok(())
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE if w.0 != 0 => {
            let r = &mut *(l.0 as *mut RECT);
            if IsZoomed(hwnd).as_bool() {
                let mut mi = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi)
                    .as_bool()
                {
                    *r = mi.rcWork;
                }
            } else if GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_THICKFRAME.0 != 0 {
                r.left += 4;
                r.right -= 4;
                r.top += 4;
                r.bottom -= 4;
            }
            return LRESULT(0);
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(l.0 as *mut MINMAXINFO);
            let dpi = GetDpiForWindow(hwnd).max(96) as i32;
            info.ptMinTrackSize = POINT {
                x: 720 * dpi / 96,
                y: 520 * dpi / 96,
            };
            return LRESULT(0);
        }
        WM_DPICHANGED => {
            let r = &*(l.0 as *const RECT);
            let _ = SetWindowPos(
                hwnd,
                None,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            return LRESULT(0);
        }
        WM_SIZE | WM_MOVE if !IsIconic(hwnd).as_bool() => queue(hwnd, Event::Resize),
        WM_TIMER if w.0 == 74 => {
            let _ = KillTimer(Some(hwnd), 74);
            queue(hwnd, Event::Flush);
            return LRESULT(0);
        }
        WM_TIMER if w.0 == 73 => {
            queue(hwnd, Event::Idle);
            return LRESULT(0);
        }
        WM_CLOSE => {
            queue(hwnd, Event::Command(json!({"cmd":"quit"})));
            return LRESULT(0);
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, w, l)
}
