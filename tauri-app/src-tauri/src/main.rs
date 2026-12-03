// Tauri desktop shell: serves the embedded frontend (site demo + local wasm)
// through the WebView2-backed asset protocol. No native commands are exposed;
// all PDF processing runs in the WebAssembly engine inside the page worker.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running pdf-inspector tauri application");
}
