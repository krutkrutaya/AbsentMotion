fn main() {
    slint_build::compile("ui/app.slint").expect("compile ui/app.slint");
    println!("cargo:rerun-if-changed=ui");
}
