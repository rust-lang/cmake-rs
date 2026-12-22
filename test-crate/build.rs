use std::fs;
use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let src = out.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        src.join("CMakeLists.txt"),
        concat!(
            "cmake_minimum_required(VERSION 3.10)\n",
            "project(configure_only NONE)\n",
            "configure_file(generated.h.in include/generated.h @ONLY)\n",
            "add_custom_target(build_step ALL\n",
            "    COMMAND \"${CMAKE_COMMAND}\" -E touch \"${CMAKE_BINARY_DIR}/built.txt\"\n",
            ")\n",
        ),
    )
    .unwrap();
    fs::write(
        src.join("generated.h.in"),
        "#define GENERATED_SETTING \"@GENERATED_SETTING@\"\n",
    )
    .unwrap();

    let build_dir = out.join("build");
    let header = build_dir.join("include/generated.h");
    let built = build_dir.join("built.txt");

    let mut config = cmake::Config::new(src);
    config.out_dir(&out).define("GENERATED_SETTING", "first");
    assert_eq!(config.configure(), out);
    assert_eq!(
        fs::read_to_string(&header).unwrap().trim_end(),
        "#define GENERATED_SETTING \"first\""
    );
    assert!(!built.exists());

    config.define("GENERATED_SETTING", "second");
    config.configure();
    assert_eq!(
        fs::read_to_string(&header).unwrap().trim_end(),
        "#define GENERATED_SETTING \"second\""
    );
    assert!(!built.exists());

    println!("cargo:rerun-if-changed=build.rs");
}
