//! La fiche d'identité de l'exe Windows : son nom et sa version (fix-0012), et son icône (evol-0010).
//! Le Gestionnaire des tâches affiche ce nom. cargo lance ce fichier avant de compiler l'appli.

use std::{env, fs, path::PathBuf, process::Command};

const NAME: &str = "NgBlays - Dev ToolBox";
/// Il vient avec MinGW, déjà nécessaire pour produire l'exe.
const TOOL: &str = "x86_64-w64-mingw32-windres";
/// Le logo, en plusieurs tailles : Windows prend la plus proche de celle qu'il affiche.
const ICON: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/logo.ico");

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={ICON}");
    // Les tests tournent sous Linux, où un programme n'a pas de fiche.
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    let folder = PathBuf::from(env::var_os("OUT_DIR").expect("cargo gives a folder"));
    let (source, object) = (folder.join("identity.rc"), folder.join("identity.o"));
    fs::write(&source, identity(env!("CARGO_PKG_VERSION"))).expect("the folder is writable");
    let status = Command::new(TOOL).arg(&source).arg(&object).status();
    assert!(status.is_ok_and(|status| status.success()), "{TOOL} failed");
    println!("cargo::rustc-link-arg-bins={}", object.display());
}

/// Le format des fiches de Windows. « 040904b0 » : textes en anglais, en Unicode.
fn identity(version: &str) -> String {
    let numbers = version.replace('.', ",");
    format!(
        r#"1 ICON "{ICON}"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILEOS 0x40004
FILETYPE 0x1
{{
  BLOCK "StringFileInfo"
  {{
    BLOCK "040904b0"
    {{
      VALUE "FileDescription", "{NAME}"
      VALUE "ProductName", "{NAME}"
      VALUE "FileVersion", "{version}"
      VALUE "ProductVersion", "{version}"
      VALUE "OriginalFilename", "NgBlays-DevToolBox.exe"
      VALUE "LegalCopyright", "MIT License"
    }}
  }}
  BLOCK "VarFileInfo"
  {{
    VALUE "Translation", 0x409, 0x4b0
  }}
}}
"#
    )
}
