use std::path::Path;

/// The folder Cargo leaves this build's finished libraries in, `<target>/<profile>`, for the build script whose
/// `OUT_DIR` is `out`. Cargo 1.100 put a level more between the two: `build/<package>/<hash>/out`, where it was
/// `build/<package>-<hash>/out`.
pub fn profile_dir(out: &Path) -> Option<&Path> {
    out.ancestors().find(|dir| dir.ends_with("build"))?.parent()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_profile_folder_in_each_layout_cargo_has_used() {
        for (out, profile) in [
            ("fm-lens/target/release/build/fmlens-app-0d47f1450304f471/out", "fm-lens/target/release"),
            ("fm-lens/target/release/build/fmlens-app/0d47f1450304f471/out", "fm-lens/target/release"),
            ("target/x86_64-pc-windows-msvc/debug/build/fmlens-app/0d47/out", "target/x86_64-pc-windows-msvc/debug"),
            ("C:/build/fm-lens/target/release/build/fmlens-app/0d47/out", "C:/build/fm-lens/target/release"),
        ] {
            assert_eq!(profile_dir(Path::new(out)), Some(Path::new(profile)), "{out}");
        }
    }
}
