"""Compile a self-contained native Win32 installer using MSVC or LLVM-MinGW."""
import os
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
dist = root/"dist"
payload = dist/"Vale"
native = os.name == "nt"
files = ["Vale.exe", "NOTICE.md", "README.md"]
if (payload/"WebView2Loader.dll").exists():
    files.append("WebView2Loader.dll")
files.extend("licenses/"+p.name for p in sorted((root/"docs/licenses").glob("*.txt")))
if set(files) != {p.relative_to(payload).as_posix() for p in payload.rglob("*") if p.is_file()}:
    raise SystemExit("Unexpected or missing package files. Build in a clean dist/Vale directory.")
with tempfile.TemporaryDirectory(dir=dist) as work:
    wd=Path(work)
    files.append("Uninstall.exe")
    names=",".join('L"'+name.replace("/","\\\\")+'"' for name in files)
    (wd/"payload.h").write_text("static const WCHAR *files[]={"+names+"};\n")
    for remove in (True, False):
        resources = ['101 ICON "'+(root/"assets/vale.ico").as_posix()+'"']
        resources.append('1 24 "'+(root/"installer/app.manifest").as_posix()+'"')
        if not remove:
            resources.append('102 BITMAP "'+(root/"installer/valley.bmp").as_posix()+'"')
            for i,name in enumerate(files,200):
                folder=wd if name=="Uninstall.exe" else payload
                resources.append(f'{i} RCDATA "{(folder/name).as_posix()}"')
        (wd/"art.rc").write_text("\n".join(resources)+"\n",encoding="utf-8")
        target = wd/"Uninstall.exe" if remove else dist/"Vale-Setup-x64.exe"
        source = root/"installer/setup.c"
        if native:
            resource = ["rc.exe","/nologo","/fo","art.res","art.rc"]
            build = ["cl","/std:c17","/nologo","/O1","/MT","/utf-8","/I.",*(["/DREMOVE_BUILD"] if remove else []),
                     str(source),"art.res",f"/Fe{target}", "user32.lib","gdi32.lib","shell32.lib","ole32.lib",
                     "uuid.lib","advapi32.lib","/link","/SUBSYSTEM:WINDOWS","/MACHINE:X64","/MANIFEST:NO","/DYNAMICBASE","/NXCOMPAT"]
        else:
            prefix="x86_64-w64-mingw32-"
            resource=[prefix+"windres","art.rc","-O","coff","-o","art.o"]
            build=[prefix+"gcc","-Os","-s","-municode","-mwindows","-Wall","-Wextra","-Werror","-I.",
                   *(["-DREMOVE_BUILD"] if remove else []),str(source),"art.o","-o",str(target),
                   "-luser32","-lgdi32","-lshell32","-lole32","-luuid","-ladvapi32"]
        subprocess.run(resource,cwd=wd,check=True)
        subprocess.run(build,cwd=wd,check=True)
