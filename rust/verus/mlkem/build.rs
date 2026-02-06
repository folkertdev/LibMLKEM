fn main() {
    cc::Build::new()
        .file("../../ref/poly.c")
        .include("../../ref") // so poly.h can be found
        .compile("poly");
}
