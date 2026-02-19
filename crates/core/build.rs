use std::env;
use std::path::PathBuf;

fn main() {
    // Compile C++ static library
    let mut cmake = cmake::Config::new("../../cpp");
    cmake
        .define("CMAKE_BUILD_TYPE", "Release")
        .always_configure(true);

    // Get output directory
    let dst = cmake.build();
    let lib_dir = dst.join("lib");
    let build_dir = dst.join("build").join("_deps").join("llama_cpp-build");

    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-search=native={}", build_dir.display());
    println!("cargo:rustc-link-lib=static=cmd_gen_core");

    // Link llama and ggml libraries (using dynamic libraries)
    let lib_path = dst.join("lib");
    let bin_path = dst.join("bin");

    println!("cargo:rustc-link-search=native={}", lib_path.display());
    println!("cargo:rustc-link-search=native={}", bin_path.display());
    println!("cargo:rustc-link-lib=dylib=llama");
    println!("cargo:rustc-link-lib=dylib=ggml");
    println!("cargo:rustc-link-lib=dylib=ggml-cpu");
    println!("cargo:rustc-link-lib=dylib=ggml-base");

    // Link C++ standard library (platform-dependent)
    if cfg!(target_os = "linux") {
        println!("cargo:rustc-link-lib=dylib=stdc++");
    } else if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-lib=dylib=c++");
    }

    // Generate FFI bindings
    let bindings = bindgen::Builder::default()
        .header("../../cpp/include/cmd_gen.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .allowlist_function("cmd_model_load")
        .allowlist_function("cmd_generate_json")
        .allowlist_function("cmd_generate_json_stream")
        .allowlist_function("cmd_model_free")
        .allowlist_function("cmd_free_string")
        .allowlist_type("cmd_model_config_t")
        .allowlist_type("stream_callback_t")
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings");

    println!("cargo:rerun-if-changed=../../cpp/include/cmd_gen.h");
    println!("cargo:rerun-if-changed=../../cpp/src/model.cpp");
}
