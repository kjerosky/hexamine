use std::{fs, ops::Range, path::Path};

pub struct FileAccessor {
    file_path: String,
    file_size: usize,
    contents: Vec<u8>,
}

impl FileAccessor {
    pub fn open(file_path: &str) -> Self {
        Self {
            file_path: String::from(file_path),
            file_size: Path::new(file_path).metadata().unwrap().len() as usize,
            contents: fs::read(file_path).unwrap(),
        }
    }

    // -----------------------------------------------------------------------

    pub fn size(&self) -> usize {
        self.file_size
    }

    // -----------------------------------------------------------------------

    pub fn get_contents(&self, address_range: Range<usize>) -> &[u8] {
        &self.contents[address_range]
    }
}
