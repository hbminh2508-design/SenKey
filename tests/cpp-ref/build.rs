#![allow(clippy::expect_used)]

use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf();

    let uk_src = root.join("upstream/x-unikey-1.0.4/src");
    let uv_src = root.join("upstream/uvconv/vnconv");

    println!("cargo:rerun-if-changed=c_src/uk_wrapper.cpp");
    println!("cargo:rerun-if-changed=c_src/uvconv_wrapper.cpp");

    let mut uk_build = cc::Build::new();
    uk_build
        .cpp(true)
        .include(uk_src.join("ukengine"))
        .include(uk_src.join("vnconv"))
        .include(uk_src.join("byteio"))
        .file(uk_src.join("ukengine/ukengine.cpp"))
        .file(uk_src.join("ukengine/inputproc.cpp"))
        .file(uk_src.join("ukengine/mactab.cpp"))
        .file(uk_src.join("ukengine/usrkeymap.cpp"))
        .file(uk_src.join("vnconv/charset.cpp"))
        .file(uk_src.join("vnconv/convert.cpp"))
        .file(uk_src.join("vnconv/data.cpp"))
        .file(uk_src.join("vnconv/error.cpp"))
        .file(uk_src.join("vnconv/pattern.cpp"))
        .file(uk_src.join("byteio/byteio.cpp"))
        .file(manifest_dir.join("c_src/uk_wrapper.cpp"));

    if uk_build.get_compiler().is_like_msvc() {
        uk_build
            .flag("/std:c++14")
            .flag("/W0");
    } else {
        uk_build
            .flag("-std=c++14")
            .flag("-fpermissive")
            .flag("-include")
            .flag("cstring")
            .flag("-include")
            .flag("cstdio")
            .flag("-include")
            .flag("cstdlib")
            .flag("-Wno-narrowing")
            .flag("-Wno-write-strings")
            .flag("-Wno-format-overflow")
            .flag("-Wno-unused-variable")
            .flag("-Wno-sign-compare")
            .flag("-w");
    }
    uk_build.compile("uk_ref");

    let mut uv_build = cc::Build::new();
    uv_build
        .cpp(true)
        .include(&uv_src)
        .include(uv_src.join("byteio"))
        .file(manifest_dir.join("c_src/uvconv_wrapper.cpp"));

    if uv_build.get_compiler().is_like_msvc() {
        uv_build.flag("/std:c++14").flag("/W0");
    } else {
        uv_build
            .flag("-std=c++14")
            .flag("-fpermissive")
            .flag("-include")
            .flag("cstring")
            .flag("-include")
            .flag("cstdio")
            .flag("-include")
            .flag("cstdlib")
            .flag("-Wno-narrowing")
            .flag("-Wno-write-strings")
            .flag("-Wno-format-overflow")
            .flag("-Wno-unused-variable")
            .flag("-w");
    }
    uv_build.compile("uvconv_ref");
}
