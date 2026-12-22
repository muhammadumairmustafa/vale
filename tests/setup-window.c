// Drive only a setup window created by this test, in a disposable user profile.
#define UNICODE 1
#include <stdio.h>
#include <windows.h>

int wmain(int argc, wchar_t **argv) {
    STARTUPINFOW startup = {sizeof(startup)};
    PROCESS_INFORMATION proc = {0};
    if (argc != 3)
        return 10;
    BOOL openBrowser = !lstrcmpW(argv[2], L"launch");
    if (!openBrowser && lstrcmpW(argv[2], L"install") && lstrcmpW(argv[2], L"cancel"))
        return 10;
    BOOL cancel = !lstrcmpW(argv[2], L"cancel");
    if (!CreateProcessW(argv[1], NULL, NULL, NULL, FALSE, 0, NULL, NULL, &startup, &proc))
        return 11;
    CloseHandle(proc.hThread);
    HWND frame = NULL;
    for (int i = 0; i < 300; i++) {
        DWORD pid = 0;
        frame = FindWindowW(L"ValeSetup", NULL);
        if (frame && IsWindowVisible(frame) && GetWindowThreadProcessId(frame, &pid) &&
            pid == proc.dwProcessId)
            break;
        frame = NULL;
        if (WaitForSingleObject(proc.hProcess, 50) != WAIT_TIMEOUT)
            break;
    }
    HWND link, launch, submit;
    DWORD code;
    int status = 12;
    if (!frame)
        goto done;
    link = GetDlgItem(frame, 101);
    launch = GetDlgItem(frame, 102);
    submit = GetDlgItem(frame, IDOK);
    status = 13;
    if (!link || !launch || !submit || SendMessageW(link, BM_GETCHECK, 0, 0) != BST_UNCHECKED ||
        SendMessageW(launch, BM_GETCHECK, 0, 0) != BST_CHECKED)
        goto done;
    if (cancel)
        PostMessageW(frame, WM_CLOSE, 0, 0);
    else {
        SendMessageW(openBrowser ? link : launch, BM_CLICK, 0, 0);
        LRESULT expected = openBrowser ? BST_CHECKED : BST_UNCHECKED;
        if (SendMessageW(launch, BM_GETCHECK, 0, 0) != expected ||
            SendMessageW(link, BM_GETCHECK, 0, 0) != expected)
            goto done;
        PostMessageW(submit, BM_CLICK, 0, 0);
    }
    status = 14;
    if (WaitForSingleObject(proc.hProcess, 30000) == WAIT_OBJECT_0 &&
        GetExitCodeProcess(proc.hProcess, &code) && code == (cancel ? 1u : 0u))
        status = 0;
done:
    if (status) {
        fprintf(stderr, "Installer window test failed at stage %d\n", status);
        TerminateProcess(proc.hProcess, 1);
    }
    CloseHandle(proc.hProcess);
    return status;
}
