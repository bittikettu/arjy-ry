fn main() {
    // The music is the portrait short's media folder, embedded here too.
    println!("cargo::rerun-if-changed=../esittely/media");
}
