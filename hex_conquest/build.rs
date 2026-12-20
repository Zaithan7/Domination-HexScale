//! Icone de l'exe Windows : `assets/icone/icone.ico` est compilee en ressource (windres)
//! et liee a l'exe. Rien a faire pour les autres cibles (Linux : tests et captures).

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icone/icone.ico");
    println!("cargo:rerun-if-changed=build.rs");
    let cible = std::env::var("TARGET").unwrap_or_default();
    if !cible.contains("windows") {
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    // on travaille dans OUT_DIR avec des chemins relatifs : le dossier du projet contient un espace
    std::fs::copy("assets/icone/icone.ico", out.join("icone.ico")).expect("copie de l'icone");
    std::fs::write(out.join("icone.rc"), "1 ICON \"icone.ico\"\n").expect("ecriture de icone.rc");
    let windres = if cible.contains("gnu") { "x86_64-w64-mingw32-windres" } else { "windres" };
    let ok = Command::new(windres)
        .current_dir(&out)
        .args(["icone.rc", "-O", "coff", "-o", "icone.o"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        println!("cargo:warning=windres introuvable ou en echec : exe sans icone");
        return;
    }
    println!("cargo:rustc-link-arg-bins={}", out.join("icone.o").display());
}
