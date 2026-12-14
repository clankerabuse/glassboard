fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    println!("cargo:rerun-if-changed=branding/Glassboard.ico");
    println!("cargo:rerun-if-changed=branding/app.rc");
    let kits = std::path::PathBuf::from(std::env::var_os("ProgramFiles(x86)").unwrap())
        .join("Windows Kits/10/bin");
    let rc = std::fs::read_dir(kits)
        .into_iter()
        .flatten()
        .flatten()
        .map(|sdk| sdk.path().join("x64/rc.exe"))
        .filter(|p| p.exists())
        .max()
        .unwrap_or_else(|| "rc.exe".into());
    let dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let res = dir.join("glassboard.res");
    let version = env!("CARGO_PKG_VERSION");
    let source = include_str!("branding/app.rc")
        .replace("@VERSION@", version)
        .replace("@NUM@", &version.replace(".", ","));
    let script = dir.join("glassboard.rc");
    std::fs::write(&script, source).unwrap();
    assert!(std::process::Command::new(rc)
        .args(["/nologo", "/i", "branding", "/fo"])
        .arg(&res)
        .arg(script)
        .status()
        .expect("Install Windows SDK resource compiler")
        .success());
    println!("cargo:rustc-link-arg={}", res.display());
}
