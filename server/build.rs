fn main() {
    let source = "vendor/tree-sitter-blood/src";
    println!("cargo:rerun-if-changed={source}");
    cc::Build::new()
        .include(source)
        .file(format!("{source}/parser.c"))
        .file(format!("{source}/scanner.c"))
        .compile("tree-sitter-blood");
}
