//! mv — move (rename) files.
#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::path::Path;

/// Move src to dst. If rename fails (cross-device), fall back to copy+delete.
pub fn move_file(src: &str, dst: &str, recursive: bool) -> io::Result<()> {
    let s = Path::new(src);
    let d = Path::new(dst);
    // If dst is existing dir, move into it
    let target = if d.is_dir() {
        d.join(s.file_name().unwrap_or_default())
    } else {
        d.to_path_buf()
    };
    match fs::rename(s, &target) {
        Ok(_) => Ok(()),
        Err(e) => {
            // EXDEV: cross-device — copy then remove
            if e.raw_os_error() == Some(18) {
                let opts = sigmaos_cp::CpOpts {
                    recursive,
                    ..Default::default()
                };
                sigmaos_cp::copy(src, &target.to_string_lossy(), &opts)?;
                if target.is_dir() {
                    fs::remove_dir_all(&target)?;
                } else {
                    fs::remove_file(s)?;
                }
                Ok(())
            } else {
                Err(e)
            }
        }
    }
}
