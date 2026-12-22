"""Collect the crate notices for the exact build in Cargo.lock (Python 3.11+)."""
import json
from pathlib import Path
import subprocess
data=json.loads(subprocess.check_output(["cargo","metadata","--locked","--offline","--format-version","1"]))
with open("docs/licenses/Dependencies.txt","w",encoding="utf8") as out:
    for package in sorted(data['packages'],key=lambda p:p['name']):
        if not package["source"]: continue
        name, version = package["name"],package["version"]
        print(f"{name} {version}  {package['license']}\nhttps://crates.io/crates/{name}/{version}",file=out)
        root=Path(package["manifest_path"]).parent
        paths=sorted(p for p in root.rglob("*") if p.is_file() and p.name.upper().startswith(("LICENSE","COPYING","NOTICE","COPYRIGHT")))
        if not paths: print("See crate for full text:",name,package["license"])
        for path in paths:
            print(path.read_text(encoding="utf8",errors="replace"),file=out)
        print("\n"+"-"*72+"\n",file=out)
