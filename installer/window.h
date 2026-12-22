// One Win32 window, with real keyboard-accessible checkbox and button controls.
static HWND shortcuts, launch, submit;
static HFONT titleFont, normalFont, smallFont, boldFont;
static HBITMAP art;
static HBRUSH paper;
static BOOL upgrade, busy;
static int w, h;
#define PAPER RGB(252, 253, 255)
#define INK RGB(16, 31, 67)
#define SLATE RGB(75, 97, 137)
static int x(int v) { return MulDiv(v, w, 920); }
static int y(int v) { return MulDiv(v, h, 582); }
static HFONT font(int px, int weight) {
    return CreateFontW(-min(x(px), y(px)), 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, 0, 0,
                       CLEARTYPE_QUALITY, DEFAULT_PITCH, L"Segoe UI");
}
static void text(HDC dc, PCWSTR s, HFONT f, COLORREF c, RECT box, UINT flags) {
    SelectObject(dc, f);
    SetTextColor(dc, c);
    SetBkMode(dc, TRANSPARENT);
    DrawTextW(dc, s, -1, &box, flags | DT_NOPREFIX);
}
static void line(HDC dc, PCWSTR s, HFONT f, COLORREF c, int left, int top, int bottom, UINT flags) {
    RECT r = {x(left), y(top), x(868), y(bottom)};
    text(dc, s, f, c, r, flags);
}
static void roundBox(HDC dc, RECT r, COLORREF color, int radius) {
    HBRUSH brush = CreateSolidBrush(color);
    HGDIOBJ old = SelectObject(dc, brush), pen = SelectObject(dc, GetStockObject(NULL_PEN));
    RoundRect(dc, r.left, r.top, r.right, r.bottom, x(radius), y(radius));
    SelectObject(dc, old);
    SelectObject(dc, pen);
    DeleteObject(brush);
}
static void paint(HWND window) {
    PAINTSTRUCT ps;
    HDC dc = BeginPaint(window, &ps);
    HDC src = CreateCompatibleDC(dc);
    HGDIOBJ old = SelectObject(src, art);
    FillRect(dc, &ps.rcPaint, paper);
    SetStretchBltMode(dc, HALFTONE);
    SetBrushOrgEx(dc, 0, 0, NULL);
    StretchBlt(dc, 0, 0, x(396), h, src, 0, 0, 396, 582, SRCCOPY);
    SelectObject(src, old);
    DeleteDC(src);
    line(dc, upgrade ? L"Update Vale" : L"Install Vale", titleFont, INK, 445, 78, 138, DT_SINGLELINE);
    line(dc,
         upgrade ? L"Close all Vale windows before updating. Your bookmarks and profiles will be kept."
                 : L"A lightweight browser with built-in ad blocking and tabs that sleep when "
                   L"you\u2019re away.",
         normalFont, SLATE, 446, 148, 209, DT_WORDBREAK);
    RECT card = {x(445), y(219), x(870), y(300)};
    roundBox(dc, card, RGB(234, 241, 255), 29);
    line(dc, L"Install location", boldFont, RGB(32, 66, 129), 465, 233, 259, DT_SINGLELINE);
    line(dc, dir, smallFont, SLATE, 465, 262, 289, DT_SINGLELINE | DT_PATH_ELLIPSIS);
    line(dc, L"Version " VERSION L"    \u00b7    Windows 64-bit    \u00b7    Current user", smallFont,
         SLATE, 445, 486, 518, DT_CENTER | DT_SINGLELINE);
    EndPaint(window, &ps);
}
static HWND button(HWND parent, int id, PCWSTR name, int top, int height, DWORD style) {
    HWND c = CreateWindowW(L"BUTTON", name, WS_CHILD | WS_VISIBLE | WS_TABSTOP | style, x(445), y(top),
                           x(425), y(height), parent, (HMENU)(INT_PTR)id, GetModuleHandleW(NULL), NULL);
    if (c)
        SendMessageW(c, WM_SETFONT, (WPARAM)normalFont, TRUE);
    return c;
}
static LRESULT CALLBACK procedure(HWND window, UINT msg, WPARAM wp, LPARAM lp) {
    switch (msg) {
    case WM_CREATE: {
        RECT area;
        GetClientRect(window, &area);
        w = area.right;
        h = area.bottom;
        paper = CreateSolidBrush(PAPER);
        titleFont = font(38, 700);
        normalFont = font(16, 400);
        smallFont = font(13, 400);
        boldFont = font(16, 600);
        art = LoadBitmapW(GetModuleHandleW(NULL), MAKEINTRESOURCEW(102));
        shortcuts = button(window, 101, L"Create a &desktop shortcut", 320, 34, BS_AUTOCHECKBOX);
        launch = button(window, 102, L"&Open Vale after installation", 359, 34, BS_AUTOCHECKBOX);
        submit =
            button(window, IDOK, upgrade ? L"Update Vale" : L"Install Vale", 416, 52, BS_OWNERDRAW);
        if (!art || !shortcuts || !launch || !submit)
            return -1;
        SendMessageW(launch, BM_SETCHECK, BST_CHECKED, 0);
        if (exists(desktop)) {
            SendMessageW(shortcuts, BM_SETCHECK, BST_CHECKED, 0);
            EnableWindow(shortcuts, FALSE);
        }
        return 0;
    }
    case WM_CTLCOLORBTN:
    case WM_CTLCOLORSTATIC:
        SetTextColor((HDC)wp, INK);
        SetBkColor((HDC)wp, PAPER);
        return (LRESULT)paper;
    case WM_PAINT:
        paint(window);
        return 0;
    case WM_DRAWITEM: {
        DRAWITEMSTRUCT *a = (DRAWITEMSTRUCT *)lp;
        if (a->CtlID != IDOK)
            break;
        FillRect(a->hDC, &a->rcItem, paper);
        roundBox(a->hDC, a->rcItem, (a->itemState & ODS_SELECTED) ? RGB(20, 58, 186) : RGB(36, 85, 235),
                 26);
        text(a->hDC,
             busy      ? L"Installing\u2026"
             : upgrade ? L"Update Vale    \u2192"
                       : L"Install Vale    \u2192",
             boldFont, RGB(255, 255, 255), a->rcItem, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
        if (a->itemState & ODS_FOCUS) {
            RECT r = a->rcItem;
            InflateRect(&r, -9, -6);
            DrawFocusRect(a->hDC, &r);
        }
        return TRUE;
    }
    case WM_COMMAND:
        if (LOWORD(wp) == IDOK && !busy) {
            busy = TRUE;
            InvalidateRect(submit, NULL, TRUE);
            UpdateWindow(submit);
            int result = install(SendMessageW(shortcuts, BM_GETCHECK, 0, 0) == BST_CHECKED,
                                 SendMessageW(launch, BM_GETCHECK, 0, 0) == BST_CHECKED);
            DestroyWindow(window);
            PostQuitMessage(result);
            return 0;
        }
        if (LOWORD(wp) != IDCANCEL)
            break;
        /* fall through */
    case WM_CLOSE:
        if (!busy) {
            DestroyWindow(window);
            PostQuitMessage(1);
        }
        return 0;
    }
    return DefWindowProcW(window, msg, wp, lp);
}
static int runSetup(HINSTANCE instance) {
    SetProcessDPIAware();
    upgrade = exists(exe);
    WNDCLASSW wc = {0};
    wc.hInstance = instance;
    wc.lpfnWndProc = procedure;
    wc.lpszClassName = L"ValeSetup";
    wc.hCursor = LoadCursorW(NULL, IDC_ARROW);
    wc.hIcon = LoadIconW(instance, MAKEINTRESOURCEW(101));
    if (!RegisterClassW(&wc))
        return failure(L"Could not initialize setup.", GetLastError());
    RECT work;
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &work, 0);
    HDC screen = GetDC(NULL);
    int dpi = GetDeviceCaps(screen, LOGPIXELSX);
    ReleaseDC(NULL, screen);
    int width = min(MulDiv(920, dpi, 96),
                    min(work.right - work.left - 16, MulDiv(work.bottom - work.top - 50, 920, 582)));
    RECT rect = {0, 0, width, MulDiv(width, 582, 920)};
    DWORD style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    AdjustWindowRect(&rect, style, FALSE);
    int cw = rect.right - rect.left, ch = rect.bottom - rect.top;
    HWND frame = CreateWindowW(wc.lpszClassName, upgrade ? L"Update Vale" : L"Install Vale", style,
                               (work.left + work.right - cw) / 2, (work.top + work.bottom - ch) / 2, cw,
                               ch, NULL, NULL, instance, NULL);
    if (!frame)
        return failure(L"Could not create the setup window.", GetLastError());
    ShowWindow(frame, SW_SHOWNORMAL);
    UpdateWindow(frame);
    SetForegroundWindow(frame);
    MSG msg;
    while (GetMessageW(&msg, NULL, 0, 0) > 0) {
        if (msg.message == WM_KEYDOWN && (msg.wParam == VK_ESCAPE || msg.wParam == VK_RETURN)) {
            SendMessageW(frame, WM_COMMAND, msg.wParam == VK_ESCAPE ? IDCANCEL : IDOK, 0);
            continue;
        }
        if (!IsDialogMessageW(frame, &msg)) {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    return (int)msg.wParam;
}
