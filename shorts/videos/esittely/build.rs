// `include_media_dir!` lists media/ when the crate is compiled, and Cargo does not watch a
// folder for a macro: watch it here so a new file in media/ rebuilds the crate.
fn main() {
    println!("cargo::rerun-if-changed=media");
}
