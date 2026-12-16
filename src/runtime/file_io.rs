//! Safe-to-fail std FS calls used by Deluxe runtime outputs.
use crate::fs_guard::with;
use std::{
    fs::{self, Metadata, OpenOptions},
    io::{self, Read, Write},
    path::Path,
};

pub(super) struct File(Option<fs::File>);

impl File {
    pub(super) fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        with(|| fs::File::create(path)).map(|file| Self(Some(file)))
    }

    pub(super) fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        with(|| fs::File::open(path)).map(|file| Self(Some(file)))
    }

    pub(super) fn with_options(options: &OpenOptions, path: impl AsRef<Path>) -> io::Result<Self> {
        with(|| options.open(path)).map(|file| Self(Some(file)))
    }

    pub(super) fn metadata(&self) -> io::Result<Metadata> {
        with(|| self.0.as_ref().unwrap().metadata())
    }

    pub(super) fn sync_all(&self) -> io::Result<()> {
        with(|| self.0.as_ref().unwrap().sync_all())
    }

    pub(super) fn sync_data(&self) -> io::Result<()> {
        with(|| self.0.as_ref().unwrap().sync_data())
    }
}

impl Read for File {
    fn read(&mut self, data: &mut [u8]) -> io::Result<usize> {
        with(|| self.0.as_mut().unwrap().read(data))
    }
}

impl Write for File {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        with(|| self.0.as_mut().unwrap().write(data))
    }

    fn write_all(&mut self, data: &[u8]) -> io::Result<()> {
        with(|| self.0.as_mut().unwrap().write_all(data))
    }

    fn flush(&mut self) -> io::Result<()> {
        with(|| self.0.as_mut().unwrap().flush())
    }
}

impl Drop for File {
    fn drop(&mut self) {
        with(|| drop(self.0.take()));
    }
}

pub(super) fn create_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    with(|| fs::create_dir_all(path))
}

pub(super) fn remove_file(path: impl AsRef<Path>) -> io::Result<()> {
    with(|| fs::remove_file(path))
}

pub(super) fn rename(from: &Path, to: &Path) -> io::Result<()> {
    with(|| fs::rename(from, to))
}

pub(super) fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
    with(|| fs::write(path, contents))
}

pub(super) fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    with(|| fs::read_to_string(path))
}

pub(super) fn exists(path: &Path) -> bool {
    with(|| path.exists())
}

pub(super) fn is_file(path: &Path) -> bool {
    with(|| path.is_file())
}
