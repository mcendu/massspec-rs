// SPDX-License-Identifier: MIT
use std::{
    io::{self, Read, Seek, SeekFrom},
    mem::{MaybeUninit, transmute},
    slice,
};

use super::pf2::Precursor;
use crate::ms::Peak;

#[repr(C)]
pub struct Pf2Header {
    pub total_num: u32,
    pub title_char_len: u32,
}

impl Pf2Header {
    pub fn from_disk_repr(value: [u8; size_of::<Pf2Header>()]) -> Self {
        // SAFETY:
        // - The size of `value` matches that of Pf2Header.
        // - The contents of `value` are assumed valid.
        let raw = unsafe { transmute::<_, Pf2Header>(value) };
        Self {
            total_num: u32::from_le(raw.total_num),
            title_char_len: u32::from_le(raw.title_char_len),
        }
    }
}

#[repr(C)]
pub struct Pf2ScanHeader {
    pub scan_number: u32,
    pub count: u32,
}

impl Pf2ScanHeader {
    pub fn from_disk_repr(value: [u8; size_of::<Pf2ScanHeader>()]) -> Self {
        // SAFETY:
        // - The size of `value` matches that of Pf2ScanHeader.
        // - The contents of `value` are assumed valid.
        let raw = unsafe { transmute::<_, Pf2ScanHeader>(value) };
        Self {
            scan_number: u32::from_le(raw.scan_number),
            count: u32::from_le(raw.count),
        }
    }
}

#[repr(C)]
struct Pf2Peak {
    mass: u64,
    intensity: u64,
}

pub fn load_scan_content<T: Read>(mut reader: T, count: usize) -> io::Result<Vec<Peak>> {
    let mut uninit = Box::<[Pf2Peak]>::new_uninit_slice(count);
    {
        // type gymnastic `uninit` for use with reader
        let ptr = uninit.as_mut_ptr() as *mut u8;
        // SAFETY: `ptr` is known to be non-null and suitably sized.
        let buffer = unsafe { slice::from_raw_parts_mut(ptr, count * size_of::<Pf2Peak>()) };
        if reader.read(buffer)? < count {
            return Err(io::Error::from(io::ErrorKind::InvalidData));
        }
    }
    // SAFETY: The reader initializes the box's content.
    let loaded = unsafe { uninit.assume_init() };

    // convert to library format
    let mut result = Vec::new();
    result.reserve(count);
    for i in loaded {
        result.push(Peak {
            mass: f64::from_bits(u64::from_le(i.mass)) as f32,
            intensity: f64::from_bits(u64::from_le(i.intensity)) as f32,
        });
    }

    Ok(result)
}

pub fn skip_scan_content<T: Seek>(mut reader: T, header: &Pf2ScanHeader) -> io::Result<()> {
    let count: usize = header.count.try_into().unwrap();
    reader.seek(SeekFrom::Current(
        (count * size_of::<Pf2Peak>()).try_into().unwrap(),
    ))?;
    Ok(())
}

#[repr(C, packed)]
struct RawPrecursor {
    mass: u64,
    charge: i32,
}

pub fn load_scan_precursors<T: Read>(mut reader: T) -> io::Result<Vec<Precursor>> {
    // read count
    let mut count = MaybeUninit::<u32>::uninit();
    // SAFETY: `count` has the same memory layout as u32.
    if reader.read(unsafe { transmute::<_, &mut [u8; size_of::<u32>()]>(&mut count) })?
        < size_of::<u32>()
    {
        return Err(io::Error::from(io::ErrorKind::InvalidData));
    }
    // SAFETY: the above `if` guarantees that
    // the read fully initializes `count`.
    let count = u32::from_le(unsafe { count.assume_init() }) as usize;
    let expected = count * size_of::<RawPrecursor>();
    let mut data = Box::<[u8]>::new_uninit_slice(expected);
    // SAFETY: The reader is expected only to write and not read `data`.
    if reader.read(unsafe { transmute(&mut *data) })? < expected {
        return Err(io::Error::from(io::ErrorKind::InvalidData));
    }
    // SAFETY: the above `if` guarantees that
    // the read fully initializes `data`.
    let data = unsafe { data.assume_init() };

    let mut result: Vec<Precursor> = vec![];
    for i in data.chunks(size_of::<RawPrecursor>()) {
        // SAFETY: i is a suitably sized slice, and RawPrecursor has
        // minimal alignment requirements.
        let i = unsafe { transmute::<_, &RawPrecursor>(&i[0]) };
        result.push(Precursor {
            mass: f64::from_bits(u64::from_le(i.mass)),
            charge: i32::from_le(i.charge) as i64,
        });
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn test_file_header_decode() {
        static DATA: [u8; 8] = [1, 0, 0, 0, 4, 0, 0, 0];
        let header = Pf2Header::from_disk_repr(DATA);
        assert_eq!(header.total_num, 1);
        assert_eq!(header.title_char_len, 4);
    }

    #[test]
    pub fn test_scan_header_decode() {
        static DATA: [u8; 8] = [1, 0, 0, 0, 2, 0, 0, 0];
        let header = Pf2ScanHeader::from_disk_repr(DATA);
        assert_eq!(header.scan_number, 1);
        assert_eq!(header.count, 2);
    }

    #[test]
    pub fn test_load_data() {
        static DATA: [u64; 4] = [
            1.0f64.to_bits().to_le(),
            2.0f64.to_bits().to_le(),
            3.0f64.to_bits().to_le(),
            4.0f64.to_bits().to_le()
        ];
        // SAFETY:
        // - DATA.as_ptr() is never null.
        // - s is &[u8], and size_of_val(&DATA) indicates the size of
        //   DATA in bytes.
        let s = unsafe {
            slice::from_raw_parts(DATA.as_ptr() as *const u8, size_of_val(&DATA))
        };

        let loaded = load_scan_content(s, 2);
        assert!(loaded.is_ok());
        let Ok(loaded) = loaded else { unreachable!() };
        assert_eq!(loaded[0].mass, 1.0);
        assert_eq!(loaded[0].intensity, 2.0);
        assert_eq!(loaded[1].mass, 3.0);
        assert_eq!(loaded[1].intensity, 4.0);
    }
}
