use std::fs::File;
use std::io::{Read as _, Seek as _};

use hadris_fat::DirEntryAttrFlags;
use hadris_fat::sync::{DirectoryEntry, FatDir, FatFs};
use hadris_io::{Error, ErrorKind, Read, Seek, SeekFrom};

static IMAGE: &[u8] = include_bytes!("../test.img");

#[derive(Default)]
struct FakeFs {
    cursor: usize,
}

impl Read for FakeFs {
    fn read(&mut self, buf: &mut [u8]) -> hadris_io::Result<usize> {
        let remaining = IMAGE.len() - self.cursor;
        let to_read = buf.len().min(remaining);
        let end = self.cursor + to_read;
        buf.copy_from_slice(&IMAGE[self.cursor..end]);
        self.cursor = end;
        Ok(to_read)
    }
}

impl Seek for FakeFs {
    fn seek(&mut self, pos: SeekFrom) -> hadris_io::Result<u64> {
        let new_pos = match pos {
            SeekFrom::Start(offset) => offset as i64,
            SeekFrom::End(offset) => IMAGE.len() as i64 + offset,
            SeekFrom::Current(offset) => self.cursor as i64 + offset,
        };
        if new_pos < 0 {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "invalid seek to negative position",
            ));
        }
        self.cursor = new_pos as usize;
        Ok(self.cursor as u64)
    }
}

struct FileWrapper {
    inner: File,
    offset: u64,
}

fn std_err_to_hadris(e: std::io::Error) -> Error {
    let kind = match e.kind() {
        std::io::ErrorKind::NotFound => ErrorKind::NotFound,
        std::io::ErrorKind::PermissionDenied => ErrorKind::PermissionDenied,
        std::io::ErrorKind::ConnectionRefused => ErrorKind::ConnectionRefused,
        std::io::ErrorKind::ConnectionReset => ErrorKind::ConnectionReset,
        std::io::ErrorKind::ConnectionAborted => ErrorKind::ConnectionAborted,
        std::io::ErrorKind::NotConnected => ErrorKind::NotConnected,
        std::io::ErrorKind::AddrInUse => ErrorKind::AddrInUse,
        std::io::ErrorKind::AddrNotAvailable => ErrorKind::AddrNotAvailable,
        std::io::ErrorKind::BrokenPipe => ErrorKind::BrokenPipe,
        std::io::ErrorKind::AlreadyExists => ErrorKind::AlreadyExists,
        std::io::ErrorKind::WouldBlock => ErrorKind::WouldBlock,
        std::io::ErrorKind::InvalidInput => ErrorKind::InvalidInput,
        std::io::ErrorKind::InvalidData => ErrorKind::InvalidData,
        std::io::ErrorKind::TimedOut => ErrorKind::TimedOut,
        std::io::ErrorKind::WriteZero => ErrorKind::WriteZero,
        std::io::ErrorKind::Interrupted => ErrorKind::Interrupted,
        std::io::ErrorKind::UnexpectedEof => ErrorKind::UnexpectedEof,
        std::io::ErrorKind::OutOfMemory => ErrorKind::OutOfMemory,
        _ => ErrorKind::Other,
    };
    Error::from_kind(kind)
}

impl Read for FileWrapper {
    fn read(&mut self, buf: &mut [u8]) -> hadris_io::Result<usize> {
        std::io::Read::read(&mut self.inner, buf).map_err(std_err_to_hadris)
    }
}

impl Seek for FileWrapper {
    fn seek(&mut self, pos: SeekFrom) -> hadris_io::Result<u64> {
        let pos = match pos {
            SeekFrom::Start(n) => std::io::SeekFrom::Start(n + self.offset),
            SeekFrom::End(_) => unimplemented!(),
            SeekFrom::Current(n) => std::io::SeekFrom::Current(n),
        };
        std::io::Seek::seek(&mut self.inner, pos)
            .map(|n| n - self.offset)
            .map_err(std_err_to_hadris)
    }
}

fn main() {
    // let cursor = FakeFs::default();
    let mut dev = File::open("/dev/mmcblk0").unwrap();
    dev.seek(std::io::SeekFrom::Start(0x1BE)).unwrap(); // Seek to partition entry 1
    dev.seek(std::io::SeekFrom::Current(8)).unwrap(); // Seek to start sector
    let mut buf = [0u8; 4];
    assert_eq!(dev.read(&mut buf).unwrap(), 4);
    let sector_start = u32::from_le_bytes(buf);
    dev.seek(std::io::SeekFrom::Start(sector_start as u64 * 512))
        .unwrap();
    let cursor = FileWrapper {
        inner: dev,
        offset: dbg!(sector_start) as u64 * 512,
    };
    let fs = FatFs::open(cursor).unwrap();
    let root = fs.root_dir();
    list_dir(&root, 0);
}

fn list_dir<'a, T: Read + Seek>(dir: &FatDir<'a, T>, depth: usize) {
    let prefix = "  ".repeat(depth);
    for result in dir.entries() {
        let entry = result.unwrap();
        let DirectoryEntry::Entry(ref file_entry) = entry;
        let name = file_entry.name();
        if name == "." || name == ".." {
            continue;
        }
        if file_entry
            .attributes()
            .contains(DirEntryAttrFlags::VOLUME_ID)
        {
            continue;
        }
        println!("{}{}", prefix, name);
        if file_entry.is_directory() {
            let subdir = dir.open_entry(file_entry).unwrap();
            list_dir(&subdir, depth + 1);
        }
    }
}
