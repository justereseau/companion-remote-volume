//! Gives the Windows program its icon, shown by Explorer, the Start menu shortcut and the list of
//! installed apps.

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/remote-volume.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let icon = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("assets")
        .join("remote-volume.ico");
    // An absolute path, so the resource compiler finds the icon whatever folder it runs in.
    let script = PathBuf::from(env::var("OUT_DIR").unwrap()).join("remote-volume.rc");
    let path = icon.display().to_string().replace('\\', "\\\\");
    fs::write(&script, format!("1 ICON \"{path}\"\n")).unwrap();
    embed_resource::compile(&script, embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}
