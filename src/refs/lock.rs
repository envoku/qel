use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// A Git-compatible lock for a loose ref, HEAD, or packed-refs.
pub(super) struct RefLock {
    path: PathBuf,
    file: Option<File>,
}

impl RefLock {
    pub(super) fn acquire(target: &Path) -> io::Result<Self> {
        let mut name = target.as_os_str().to_owned();
        name.push(".lock");
        let path = PathBuf::from(name);
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|err| {
                io::Error::new(err.kind(), format!("cannot lock {}: {err}", target.display()))
            })?;
        Ok(Self { path, file: Some(file) })
    }

    pub(super) fn commit(mut self, target: &Path, data: &[u8]) -> io::Result<()> {
        let mut file = self.file.take().unwrap();
        let result = file.write_all(data).and_then(|()| file.sync_all());
        drop(file);
        result?;
        fs::rename(&self.path, target)?;
        self.path.clear();
        Ok(())
    }
}

impl Drop for RefLock {
    fn drop(&mut self) {
        drop(self.file.take());
        if !self.path.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.path);
        }
    }
}
