use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn find_rc() -> Option<PathBuf> {
    if let Ok(path) = env::var("PATH") {
        for dir in env::split_paths(&path) {
            let p = dir.join("rc.exe");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(kits) {
        let mut versions: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        for v in versions.into_iter().rev() {
            let p = v.join("x64").join("rc.exe");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ico = manifest_dir.join("assets").join("app.ico");
    let rc_bin = find_rc().expect("嵌入 EXE 版本信息需要 Windows SDK 的 rc.exe");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_file = out_dir.join("app.rc");
    let res_file = out_dir.join("app.res");
    let icon = if ico.is_file() {
        let path = ico.to_string_lossy().replace('\\', "\\\\");
        format!("1 ICON \"{path}\"")
    } else {
        String::new()
    };
    // Windows 数值版本由四个 16 位整数构成，字符串保留完整的 Cargo 版本。
    let [major, minor, patch] = [
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH"),
    ]
    .map(|part| part.parse::<u16>().expect("Windows 版本号各段不能超过 65535"));
    let version = env!("CARGO_PKG_VERSION");
    let resource = format!(
        r#"#pragma code_page(65001)
{icon}
LANGUAGE 4, 2
1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS 0x40004
FILETYPE 1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "080404B0"
        BEGIN
            VALUE "FileDescription", "邻语 · Linyu"
            VALUE "FileVersion", "{version}"
            VALUE "InternalName", "linyu"
            VALUE "OriginalFilename", "linyu.exe"
            VALUE "ProductName", "邻语 · Linyu"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0804, 1200
    END
END
"#
    );
    fs::write(&rc_file, resource).unwrap();
    let status = Command::new(rc_bin)
        .args(["/nologo", "/fo"])
        .arg(&res_file)
        .arg(&rc_file)
        .status()
        .expect("failed to invoke rc.exe");
    assert!(status.success(), "rc.exe failed to compile app.rc");
    println!("cargo:rustc-link-arg-bin=linyu={}", res_file.display());
}
