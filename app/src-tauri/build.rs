fn main() {
    // docs/comandos/nueva-academia.md va dentro del ejecutable (src/claude.rs).
    println!("cargo:rerun-if-changed=../../docs/comandos/nueva-academia.md");
    tauri_build::build()
}
