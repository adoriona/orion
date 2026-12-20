use std::path::Path;

const HEADER: &str = "include/orion.h";
const UPDATE_ENV: &str = "ORION_UPDATE_HEADER";

#[test]
fn checked_in_header_matches_the_rust_api() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config = cbindgen::Config::from_root_or_default(crate_dir);
    let mut generated = Vec::new();
    cbindgen::generate_with_config(crate_dir, config)
        .expect("cbindgen parses the crate")
        .write(&mut generated);
    let generated = String::from_utf8(generated).unwrap();
    let path = crate_dir.join(HEADER);
    if std::env::var_os(UPDATE_ENV).is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &generated).unwrap();
        return;
    }
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        current == generated,
        "{HEADER} is stale: run `packages/tooling/dev.sh header`"
    );
}
