extern crate napi_build;

fn main() {
    napi_build::setup();

    // Set the binary name for the output .node file
    println!("cargo:rustc-cfg=napi_binary_name=\"zod_arrow\"");
}
