fn main() {
    println!("cargo:rerun-if-env-changed=SLATEPENCIL_DESKTOP_URL");
    tauri_build::build();
}
