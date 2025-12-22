use std::{env, error::Error, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let profile = env::var("PROFILE").unwrap_or_default();
    let base_version = env::var("CARGO_PKG_VERSION")?;

    if profile == "release" {
        println!("cargo:rustc-env=SEE_THROUGH_WINDOWS_VERSION={base_version}");
    } else {
        let build_number = read_build_number();
        println!("cargo:rustc-env=SEE_THROUGH_WINDOWS_VERSION={base_version}-dev.{build_number}");
    }

    println!("cargo:rerun-if-changed=.buildnumber");

    Ok(())
}

fn read_build_number() -> u32 {
    const PATH_STR: &str = ".buildnumber";
    let path = Path::new(PATH_STR);
    if !path.exists() {
        let _ = fs::write(path, "0");
        return 0;
    }

    fs::read_to_string(path)
        .map(|contents| contents.trim().parse::<u32>().unwrap_or(0))
        .unwrap_or(0)
}
