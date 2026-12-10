use std::path::PathBuf;

const SRC_FOLDER: &str = "src";
const C_FOLDER: &str = "C";

pub struct BuildableCFile {
    pub path: PathBuf,
    pub name: String
}

impl From<(&str, &str)> for BuildableCFile {
    fn from((filename, name): (&str, &str)) -> Self {
        BuildableCFile {
            path: PathBuf::from(SRC_FOLDER).join(C_FOLDER).join(filename),
            name: name.to_string()
        }
    }
}


fn build_c_file(buildabe_c_file: BuildableCFile) {
    // cc prints its own `rerun-if-env-changed` lines, and once a build script
    // prints any `rerun-if-*` line Cargo stops rerunning it on file changes:
    // without this an edited .c file is never recompiled.
    println!("cargo:rerun-if-changed={}", buildabe_c_file.path.display());
    cc::Build::new()
        .file(buildabe_c_file.path)
        .compile(&buildabe_c_file.name);
}


fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    build_c_file(("append.c", "append").into());
    build_c_file(("date_prefix.c", "date_prefix").into());
}
