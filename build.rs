use base64::{engine::general_purpose::STANDARD, Engine};
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=assets");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        let dir = env::var("OUT_DIR").unwrap();
        let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
        let obj = Path::new(&dir).join(if msvc { "vale.res" } else { "vale.o" });
        let mut rc = std::process::Command::new(if msvc {
            "rc.exe"
        } else {
            "x86_64-w64-mingw32-windres"
        });
        if msvc {
            rc.args(["/nologo", "/fo"]).arg(&obj).arg("assets/Vale.rc");
        } else {
            rc.args(["assets/Vale.rc", "-O", "coff", "-o"]).arg(&obj);
        }
        assert!(rc
            .status()
            .expect("Windows resource compiler is required")
            .success());
        println!("cargo:rustc-link-arg-bin=vale-browser={}", obj.display());
    }
    let welcome = fs::read_to_string("ui/welcome.html")
        .unwrap()
        .replace(
            "<!--VALLEY-->",
            &fs::read_to_string("assets/valley.svg").unwrap(),
        )
        .replace(
            "<!--ICON-->",
            &fs::read_to_string("assets/vale.svg").unwrap(),
        );
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("welcome.html"),
        welcome,
    )
    .unwrap();
    let mut html = fs::read_to_string("ui/index.html")
        .unwrap()
        .replace("/*STYLE*/", &fs::read_to_string("ui/style.css").unwrap())
        .replace("/*SCRIPT*/", &fs::read_to_string("ui/app.js").unwrap());
    let mut files: Vec<_> = fs::read_dir("ui/art")
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    let mut images = Vec::new();
    for path in files {
        let name = path.file_stem().unwrap().to_str().unwrap();
        let format = path.extension().unwrap().to_str().unwrap();
        let format = if format == "svg" { "svg+xml" } else { format };
        let data = STANDARD.encode(fs::read(&path).unwrap());
        images.push(format!("'{name}':'data:image/{format};base64,{data}'"));
    }
    html = html.replace("/*ART*/", &images.join(","));
    assert!(
        html.len() < 2_000_000,
        "WebView2 NavigateToString size limit"
    );
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("shell.html"),
        html,
    )
    .unwrap();
}
