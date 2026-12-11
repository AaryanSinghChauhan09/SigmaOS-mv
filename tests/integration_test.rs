use sigmaos_mv::move_file;
use std::fs;

#[test]
fn renames_file() {
    let dir = std::env::temp_dir().join(format!("sigmv-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let src = dir.join("a");
    let dst = dir.join("b");
    fs::write(&src, b"x").unwrap();
    move_file(src.to_str().unwrap(), dst.to_str().unwrap(), false).unwrap();
    assert!(!src.exists());
    assert!(dst.exists());
    let _ = fs::remove_dir_all(&dir);
}
