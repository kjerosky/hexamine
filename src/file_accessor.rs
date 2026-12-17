use std::{fs::File, io::{Read, Seek, SeekFrom}, ops::Range, path::Path};

const CONTENTS_SIZE: usize = 16384;

pub struct FileAccessor {
    file_path: String,
    file_size: usize,
    loaded_contents: [u8; CONTENTS_SIZE],
    loaded_contents_starting_address: usize,
}

impl FileAccessor {
    pub fn open(file_path: &str) -> Self {
        let mut new_instance = Self {
            file_path: String::from(file_path),
            file_size: Path::new(file_path).metadata().unwrap().len() as usize,
            loaded_contents: [0; CONTENTS_SIZE],
            loaded_contents_starting_address: 0,
        };

        new_instance.read_from_file(0);

        new_instance
    }

    // -----------------------------------------------------------------------

    pub fn size(&self) -> usize {
        self.file_size
    }

    // -----------------------------------------------------------------------

    fn read_from_file(&mut self, starting_address: u64) {
        let mut file = File::open(self.file_path.as_str()).unwrap();
        file.seek(SeekFrom::Start(starting_address)).unwrap();
        file.read(&mut self.loaded_contents).unwrap();

        self.loaded_contents_starting_address = starting_address as usize;
    }

    // -----------------------------------------------------------------------

    pub fn get_contents(&mut self, address_range: Range<usize>) -> &[u8] {
        let is_range_start_before_loaded_contents =
            address_range.start < self.loaded_contents_starting_address;
        let is_range_end_after_loaded_contents =
            address_range.end > self.loaded_contents_starting_address + self.loaded_contents.len();
        if is_range_start_before_loaded_contents || is_range_end_after_loaded_contents {
            let middle_address = address_range.start + address_range.len() / 2;

            let new_starting_address = middle_address.saturating_sub(CONTENTS_SIZE / 2) as u64;
            let new_starting_address = new_starting_address.min((self.file_size - CONTENTS_SIZE) as u64);
            let new_starting_address = new_starting_address.max(0);

            self.read_from_file(new_starting_address);
        }

        let loaded_contents_range =
            (address_range.start - self.loaded_contents_starting_address)..
            (address_range.end - self.loaded_contents_starting_address)
        ;
        &self.loaded_contents[loaded_contents_range]
    }
}
