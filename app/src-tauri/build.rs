fn main() {
    // docs/comandos/nueva-academia.md va dentro del ejecutable (src/claude.rs).
    println!("cargo:rerun-if-changed=../../docs/comandos/nueva-academia.md");
    for f in ["../../AGENTS.md", "../../docs/formato-json.md", "../../docs/comandos/corregir.md", "../../docs/comandos/nuevo-dia.md"] {
        println!("cargo:rerun-if-changed={f}");
    }
    tauri_build::build()
}
