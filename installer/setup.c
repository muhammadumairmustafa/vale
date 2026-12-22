// Standalone x64 installer. The browser, its DLLs and WebView2 are never loaded here.
#define UNICODE 1
#define _UNICODE 1
#define COBJMACROS
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <shlobj.h>
#include <stdio.h>
#include <strsafe.h>
#include "payload.h"

#define APP L"Vale"
#define VERSION L"0.4.0"
#define CLIENT L"Software\\Clients\\StartMenuInternet\\Vale"
#define PROG L"Software\\Classes\\ValeHTML"
#define UNINST L"Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vale"
#define APPS L"Software\\RegisteredApplications"
#define COUNT (sizeof(files) / sizeof(files[0]))
#define PATHBUF 1024
#define JOIN(dst, base, leaf) StringCchPrintfW(dst, PATHBUF, L"%s\\%s", base, leaf)

static WCHAR dir[PATHBUF], exe[PATHBUF], uninst[PATHBUF], menu[PATHBUF], desktop[PATHBUF];
static BOOL silent;
static BOOL exists(PCWSTR path) { return GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES; }
static int failure(PCWSTR what, DWORD error) {
    if (!silent) {
        WCHAR msg[2048], detail[512] = {0};
        FormatMessageW(FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS, NULL, error, 0,
                       detail, 512, NULL);
        StringCchPrintfW(msg, 2048, L"%s\n\n%s\n\nWindows error %lu. %s", what, dir, error, detail);
        MessageBoxW(NULL, msg, L"Vale Setup", MB_OK | MB_ICONERROR | MB_SETFOREGROUND);
    }
    return 2;
}
static BOOL paths(void) {
    WCHAR base[MAX_PATH];
    if (FAILED(SHGetFolderPathW(NULL, CSIDL_LOCAL_APPDATA | CSIDL_FLAG_CREATE, NULL, 0, base)))
        return FALSE;
    JOIN(dir, base, L"Programs\\Vale");
    JOIN(exe, dir, L"Vale.exe");
    JOIN(uninst, dir, L"Uninstall.exe");
    if (FAILED(SHGetFolderPathW(NULL, CSIDL_PROGRAMS | CSIDL_FLAG_CREATE, NULL, 0, base)))
        return FALSE;
    JOIN(menu, base, L"Vale.lnk");
    if (FAILED(SHGetFolderPathW(NULL, CSIDL_DESKTOPDIRECTORY, NULL, 0, base)))
        return FALSE;
    JOIN(desktop, base, L"Vale.lnk");
    return TRUE;
}
static DWORD checkFiles(BOOL removing) {
    for (size_t i = 0; i < COUNT; i++) {
        WCHAR path[PATHBUF];
        JOIN(path, dir, files[i]);
        if (!exists(path) || (removing && !lstrcmpiW(path, uninst)))
            continue;
        HANDLE h = CreateFileW(path, GENERIC_WRITE | DELETE, FILE_SHARE_READ | FILE_SHARE_DELETE, NULL,
                               OPEN_EXISTING, 0, NULL);
        if (h == INVALID_HANDLE_VALUE)
            return GetLastError();
        CloseHandle(h);
    }
    return 0;
}

#ifdef REMOVE_BUILD
static int removeVale(void) {
    WCHAR self[PATHBUF], temp[MAX_PATH], moved[MAX_PATH], path[PATHBUF];
    if (!GetModuleFileNameW(NULL, self, PATHBUF) || lstrcmpiW(self, uninst))
        return failure(L"Uninstall from the installed Vale folder.", ERROR_BAD_PATHNAME);
    if (!silent &&
        MessageBoxW(NULL, L"Remove Vale from this account?\nYour browsing data will be kept.",
                    L"Uninstall Vale", MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) != IDYES)
        return 1;
    DWORD error = checkFiles(TRUE);
    if (error)
        return failure(L"Close all Vale windows before uninstalling.", error);
    // Move our own running image out of the install folder. Do not run a shell or delete arbitrary
    // paths.
    if (!GetTempPathW(MAX_PATH, temp) || !GetTempFileNameW(temp, L"Vle", 0, moved) ||
        !MoveFileExW(uninst, moved, MOVEFILE_REPLACE_EXISTING))
        return failure(L"Could not prepare the uninstaller.", GetLastError());
    for (size_t i = 0; i < COUNT; i++) {
        JOIN(path, dir, files[i]);
        if (exists(path) && !DeleteFileW(path)) {
            error = GetLastError();
            MoveFileW(moved, uninst);
            return failure(L"Could not remove a Vale file.", error);
        }
    }
    DWORD owns = 0, size = sizeof(owns);
    RegGetValueW(HKEY_CURRENT_USER, UNINST, L"DesktopShortcut", RRF_RT_REG_DWORD, NULL, &owns, &size);
    if (owns)
        DeleteFileW(desktop);
    DeleteFileW(menu);
    RegDeleteKeyValueW(HKEY_CURRENT_USER, APPS, APP);
    RegDeleteTreeW(HKEY_CURRENT_USER, PROG);
    RegDeleteTreeW(HKEY_CURRENT_USER, CLIENT);
    RegDeleteTreeW(HKEY_CURRENT_USER, UNINST);
    JOIN(path, dir, L"licenses");
    RemoveDirectoryW(path);
    RemoveDirectoryW(dir);
    // On systems that lock running images the temporary file remains until temp cleanup.
    DeleteFileW(moved);
    return 0;
}
#else
static BOOL shortcut(PCWSTR name) {
    IShellLinkW *link = NULL;
    IPersistFile *file = NULL;
    HRESULT hr = CoCreateInstance(&CLSID_ShellLink, NULL, CLSCTX_INPROC_SERVER, &IID_IShellLinkW,
                                  (void **)&link);
    if (SUCCEEDED(hr))
        hr = IShellLinkW_SetPath(link, exe);
    if (SUCCEEDED(hr))
        hr = IShellLinkW_SetWorkingDirectory(link, dir);
    if (SUCCEEDED(hr))
        hr = IShellLinkW_SetIconLocation(link, exe, 0);
    if (SUCCEEDED(hr))
        hr = IShellLinkW_QueryInterface(link, &IID_IPersistFile, (void **)&file);
    if (SUCCEEDED(hr))
        hr = IPersistFile_Save(file, name, TRUE);
    if (file)
        IPersistFile_Release(file);
    if (link)
        IShellLinkW_Release(link);
    return SUCCEEDED(hr);
}
static DWORD registerVale(BOOL makeDesktop) {
    WCHAR open[PATHBUF], handler[PATHBUF], remove[PATHBUF], icon[PATHBUF];
    StringCchPrintfW(open, PATHBUF, L"\"%s\"", exe);
    StringCchPrintfW(handler, PATHBUF, L"\"%s\" \"%%1\"", exe);
    StringCchPrintfW(remove, PATHBUF, L"\"%s\"", uninst);
    StringCchPrintfW(icon, PATHBUF, L"%s,0", exe);
    struct {
        PCWSTR key, name, text;
    } values[] = {{UNINST, L"DisplayName", L"Vale Browser"},
                  {UNINST, L"DisplayVersion", VERSION},
                  {UNINST, L"DisplayIcon", exe},
                  {UNINST, L"UninstallString", remove},
                  {UNINST, L"InstallLocation", dir},
                  {CLIENT, NULL, APP},
                  {CLIENT L"\\DefaultIcon", NULL, icon},
                  {CLIENT L"\\shell\\open\\command", NULL, open},
                  {CLIENT L"\\Capabilities", L"ApplicationName", APP},
                  {CLIENT L"\\Capabilities", L"ApplicationDescription", L"Vale browser for the web"},
                  {CLIENT L"\\Capabilities\\URLAssociations", L"http", L"ValeHTML"},
                  {CLIENT L"\\Capabilities\\URLAssociations", L"https", L"ValeHTML"},
                  {PROG, NULL, L"Vale HTML"},
                  {PROG, L"URL Protocol", L""},
                  {PROG L"\\DefaultIcon", NULL, icon},
                  {PROG L"\\shell\\open\\command", NULL, handler},
                  {APPS, APP, CLIENT L"\\Capabilities"}};
    for (size_t i = 0; i < ARRAYSIZE(values); i++) {
        LSTATUS s = RegSetKeyValueW(HKEY_CURRENT_USER, values[i].key, values[i].name, REG_SZ,
                                    values[i].text, (lstrlenW(values[i].text) + 1) * sizeof(WCHAR));
        if (s)
            return s;
    }
    if (!shortcut(menu))
        return ERROR_CANNOT_MAKE;
    if (makeDesktop && !exists(desktop)) {
        if (!shortcut(desktop))
            return ERROR_CANNOT_MAKE;
        DWORD owns = 1;
        return RegSetKeyValueW(HKEY_CURRENT_USER, UNINST, L"DesktopShortcut", REG_DWORD, &owns,
                               sizeof(owns));
    }
    return 0;
}
typedef struct {
    WCHAR temp[MAX_PATH], backup[MAX_PATH], path[PATHBUF];
    BOOL replaced, installed;
} Change;
static Change plan[COUNT];
static DWORD deploy(void) {
    DWORD err = checkFiles(FALSE);
    if (err)
        return err;
    WCHAR licenses[PATHBUF];
    JOIN(licenses, dir, L"licenses");
    if (lstrlenW(licenses) > MAX_PATH - 20)
        return ERROR_FILENAME_EXCED_RANGE;
    int rc = SHCreateDirectoryExW(NULL, licenses, NULL);
    if (rc != ERROR_SUCCESS && rc != ERROR_ALREADY_EXISTS && rc != ERROR_FILE_EXISTS)
        return rc;
    // Extract everything before replacing any part of a working installation.
    for (size_t i = 0; i < COUNT; i++) {
        Change *item = &plan[i];
        JOIN(item->path, dir, files[i]);
        HRSRC res = FindResourceW(NULL, MAKEINTRESOURCEW(200 + i), RT_RCDATA);
        if (!res) {
            err = ERROR_RESOURCE_DATA_NOT_FOUND;
            break;
        }
        DWORD n = SizeofResource(NULL, res), written = 0;
        const void *bytes = LockResource(LoadResource(NULL, res));
        if (!bytes || !n) {
            err = ERROR_INVALID_DATA;
            break;
        }
        if (!GetTempFileNameW(dir, L"Vle", 0, item->temp)) {
            err = GetLastError();
            break;
        }
        HANDLE f = CreateFileW(item->temp, GENERIC_WRITE, 0, NULL, TRUNCATE_EXISTING,
                               FILE_ATTRIBUTE_NORMAL, NULL);
        if (f == INVALID_HANDLE_VALUE) {
            err = GetLastError();
            break;
        }
        if (!WriteFile(f, bytes, n, &written, NULL) || written != n || !FlushFileBuffers(f))
            err = ERROR_WRITE_FAULT;
        CloseHandle(f);
        if (err)
            break;
    }
    for (size_t i = 0; !err && i < COUNT; i++) {
        Change *item = &plan[i];
        if (exists(item->path)) {
            if (!GetTempFileNameW(dir, L"Old", 0, item->backup) ||
                !MoveFileExW(item->path, item->backup, MOVEFILE_REPLACE_EXISTING)) {
                err = GetLastError();
                break;
            }
            item->replaced = TRUE;
        }
        if (!MoveFileW(item->temp, item->path)) {
            err = GetLastError();
            break;
        }
        item->installed = TRUE;
    }
    for (size_t i = COUNT; i > 0; i--) {
        Change *item = &plan[i - 1];
        if (err && item->installed)
            DeleteFileW(item->path);
        if (err && item->replaced)
            MoveFileW(item->backup, item->path);
        else if (item->backup[0])
            DeleteFileW(item->backup);
        if (item->temp[0] && !item->installed)
            DeleteFileW(item->temp);
    }
    return err;
}
static int install(BOOL link, BOOL launch) {
    DWORD err = deploy();
    if (err)
        return failure(L"Could not install Vale. Close any open Vale windows and try again.", err);
    err = registerVale(link);
    if (err)
        return failure(L"Vale files were installed but Windows registration failed. Retry setup.", err);
    if (launch) {
        SHELLEXECUTEINFOW sei = {0};
        sei.cbSize = sizeof(sei);
        sei.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI;
        sei.lpFile = exe;
        sei.lpDirectory = dir;
        sei.nShow = SW_SHOWNORMAL;
        if (!ShellExecuteExW(&sei))
            return failure(L"Vale was installed but Windows could not start it.", GetLastError());
        if (sei.hProcess) {
            DWORD code = 0;
            BOOL stopped = WaitForSingleObject(sei.hProcess, 1000) == WAIT_OBJECT_0;
            GetExitCodeProcess(sei.hProcess, &code);
            CloseHandle(sei.hProcess);
            if (stopped && code)
                return failure(L"Vale is installed but closed during startup. Check the Microsoft Edge "
                               L"WebView2 Runtime.",
                               code);
        }
    }
    return 0;
}
#include "window.h"
#endif

int WINAPI wWinMain(HINSTANCE instance, HINSTANCE prev, LPWSTR args, int show) {
    (void)prev;
    (void)show;
    silent = !lstrcmpiW(args, L"/S");
    if (!paths())
        return failure(L"Windows profile folders are unavailable.", ERROR_PATH_NOT_FOUND);
#ifdef REMOVE_BUILD
    (void)instance;
    return removeVale();
#else
    if (FAILED(CoInitializeEx(NULL, COINIT_APARTMENTTHREADED)))
        return failure(L"Windows COM initialization failed.", ERROR_DLL_INIT_FAILED);
    int result = silent ? install(FALSE, FALSE) : runSetup(instance);
    CoUninitialize();
    return result;
#endif
}
