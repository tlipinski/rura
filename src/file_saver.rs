use anyhow::Result;
use log::debug;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

pub trait FileSaver {
    fn save(
        &self,
        path: PathBuf,
        content: Vec<u8>,
        executable: bool,
        overwrite: bool,
    ) -> Result<()>;
}

pub struct FileSavers;

impl FileSavers {
    pub fn new() -> Box<dyn FileSaver> {
        Box::new(FsFileSaver {})
    }
}

struct FsFileSaver {}

impl FileSaver for FsFileSaver {
    fn save(
        &self,
        path: PathBuf,
        content: Vec<u8>,
        #[allow(unused_variables)] executable: bool,
        overwrite: bool,
    ) -> Result<()> {
        let mut options = OpenOptions::new();
        options.write(true);
        if overwrite {
            options.create(true).truncate(true);
        } else {
            options.create_new(true);
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(if executable { 0o755 } else { 0o644 });
        }

        let mut file = options.open(&path)?;

        debug!("Saving file {:?}, size: {:?}", path, content.len());

        file.write_all(&content)?;

        debug!("Successfully saved file: {:?}", path);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rura-file-saver-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn saves_new_file() {
        let path = temp_path("new.txt");
        FileSavers::new()
            .save(path.clone(), b"hello".to_vec(), false, false)
            .unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"hello");
    }

    #[test]
    fn refuses_existing_file_without_overwrite() {
        let path = temp_path("existing.txt");
        std::fs::write(&path, b"old").unwrap();
        let err = FileSavers::new()
            .save(path.clone(), b"new".to_vec(), false, false)
            .unwrap_err();
        let io_err = err.downcast_ref::<std::io::Error>().unwrap();
        assert_eq!(io_err.kind(), ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
    }

    #[test]
    fn overwrites_existing_file() {
        let path = temp_path("overwrite.txt");
        std::fs::write(&path, b"old content").unwrap();
        FileSavers::new()
            .save(path.clone(), b"new".to_vec(), false, true)
            .unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
    }

    #[cfg(unix)]
    #[test]
    fn sets_executable_mode() {
        use std::os::unix::fs::PermissionsExt;
        let path = temp_path("script.sh");
        FileSavers::new()
            .save(path.clone(), b"echo".to_vec(), true, false)
            .unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_ne!(mode & 0o100, 0);
    }
}
