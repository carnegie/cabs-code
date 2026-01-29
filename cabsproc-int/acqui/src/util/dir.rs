use std::io;
use std::fs;
use std::path::PathBuf;


// one possible implementation of fs::walk_dir only visiting files
pub fn visit_dirs(path: PathBuf, cb: &mut dyn FnMut(PathBuf)) -> io::Result<()> {
    let meta = fs::metadata(&path)?;
    if meta.is_dir() {
        // additional stuff to SORT the directory entries:
        let mut entries: Vec<_> = fs::read_dir(path)?.map(|r| r.unwrap()).collect();
        entries.sort_by_key(|entry| entry.path());
        for entry in entries {
            visit_dirs(entry.path(), cb)?;
        }
    } else if meta.is_file() {
        cb(path);
    }
    Ok(())
}
