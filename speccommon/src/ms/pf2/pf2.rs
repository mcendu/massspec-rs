// SPDX-License-Identifier: MIT
use std::io::{self, Read, Seek, SeekFrom};
use std::sync::Mutex;

use ahash::{HashMap, HashMapExt};
use unicase::UniCase;

use crate::ms::{Scan, ScanSource};

use super::raw::*;

pub struct Precursor {
    pub mass: f64,
    pub charge: i64,
}

struct ScanStub {
    scan_no: usize,
    peak_count: usize,
    offset: u64,
    precursors: Vec<Precursor>,
}

pub struct Pf2Search<R: Read + Seek> {
    file: Mutex<R>,
    title: String,
    scans: Vec<ScanStub>,
    index: HashMap<String, usize>,
}

impl<R: Read + Seek> Pf2Search<R> {
    pub fn try_new(mut reader: R) -> io::Result<Self> {
        let mut header = [0u8; size_of::<Pf2Header>()];
        reader.seek(SeekFrom::Start(0))?;
        reader.read(&mut header)?;
        let header = Pf2Header::from_disk_repr(header);

        let mut title = vec![0u8; header.title_char_len as usize];
        reader.read(&mut title)?;
        let title = String::from_utf8(title)
            .or_else(|_| Err(io::Error::from(io::ErrorKind::InvalidData)))?;

        // index scan data
        let mut scans = Vec::new();
        let mut index = HashMap::new();
        for _ in 0..header.total_num {
            let mut header = [0u8; size_of::<Pf2ScanHeader>()];
            reader.read(&mut header)?;
            let header = Pf2ScanHeader::from_disk_repr(header);

            let offset = reader.stream_position()?;
            skip_scan_content(&mut reader, &header)?;
            let precursors = load_scan_precursors(&mut reader)?;

            let stub = ScanStub {
                scan_no: header.scan_number as usize,
                peak_count: header.count as usize,
                offset: offset,
                precursors: precursors,
            };

            for i in 0..stub.precursors.len() {
                index.insert(Self::gen_title(&title, &stub, i), scans.len());
            }
            scans.push(stub);
        }

        Ok(Pf2Search {
            file: Mutex::new(reader),
            title,
            scans,
            index,
        })
    }

    fn gen_title(com: &str, stub: &ScanStub, precursor_index: usize) -> String {
        let scan_no = stub.scan_no;
        let precursor = &stub.precursors[precursor_index];
        UniCase::new(format!(
            "{}.{}.{}.{}.{}.dta",
            com, scan_no, scan_no, precursor.charge, precursor_index
        ))
        .to_folded_case()
    }

    pub fn len(&self) -> usize {
        self.scans.len()
    }

    /// Loads a scan in the search.
    ///
    /// # Panics
    /// This function panics if the index is out of bounds, or
    /// if the reader mutex is poisoned.
    pub fn load(&self, index: usize) -> io::Result<Scan> {
        let stub = &self.scans[index];
        let mut file = self.file.lock().unwrap();

        // load peaks
        file.seek(SeekFrom::Start(stub.offset))?;
        let peaks = load_scan_content(&mut *file, stub.peak_count)?;
        drop(file);

        // build metadata
        let metadata = [
            (
                "TITLE".into(),
                format!(
                    "{}.{}.{}.{}.{}.dta",
                    &self.title, stub.scan_no, stub.scan_no, stub.precursors[0].charge, 0
                ),
            ),
            ("SCANS".into(), stub.scan_no.to_string()),
            ("RAWSCANS".into(), format!("sn{}", stub.scan_no)),
            ("PEPMASS".into(), stub.precursors[0].mass.to_string()),
        ];

        Ok((metadata, peaks).into())
    }
}

impl<R: Read + Seek> ScanSource for Pf2Search<R> {
    fn get_scan(&self, title: &str) -> Option<Scan> {
        match self.index.get(&UniCase::new(title).to_folded_case()) {
            None => None,
            Some(i) => {
                let mut scan = self.load(*i).unwrap();
                // a scan may be referred to under multiple aliases
                // due to the "precursor" field. change TITLE to
                // reflect the alias used.
                scan.set_parameter("TITLE", title);
                Some(scan)
            },
        }
    }
}
