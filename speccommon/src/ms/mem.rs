// SPDX-License-Identifier: MIT
use std::collections::HashMap;
use std::collections::hash_map;
use std::iter::zip;
use std::ops::Index;
use std::slice;
use std::vec;

use unicase::UniCase;

use crate::ms::Scan;
use crate::ms::ScanSource;

/// Represents an in-memory collection of Peptite Mass Fingerprint (PMF)
/// or MS/MS scans.
pub struct MemorySearch {
    /// The search parameters embedded into the file.
    parameters: HashMap<String, String>,
    /// A collection of scans from the search.
    scans: Vec<Scan>,
}

impl MemorySearch {
    /// Creates a new `Search` instance.
    pub fn new() -> Self {
        MemorySearch {
            parameters: HashMap::new(),
            scans: Vec::new(),
        }
    }

    /// Gets a search parameter.
    pub fn get_parameter(&self, key: &str) -> Option<&str> {
        self.parameters.get(key).map(|s| s.as_str())
    }

    /// Sets a search parameter.
    pub fn set_parameter(&mut self, key: &str, value: &str) {
        self.parameters.insert(key.to_string(), value.to_string());
    }

    pub fn iter_parameters(&self) -> hash_map::Iter<'_, String, String> {
        self.parameters.iter()
    }

    /// Gets the number of scans in the search.
    pub fn len(&self) -> usize {
        self.scans.len()
    }

    /// Appends a scan to the search.
    pub fn push(&mut self, scan: Scan) {
        self.scans.push(scan);
    }

    /// Gets an iterator over the scans in the search.
    pub fn iter(&self) -> slice::Iter<Scan> {
        self.scans.iter()
    }
}

impl<T: IntoIterator<Item = (String, String)>, U: IntoIterator<Item = Scan>> From<(T, U)>
    for MemorySearch
{
    fn from(value: (T, U)) -> Self {
        let (params, scans) = value;
        MemorySearch {
            parameters: params.into_iter().collect(),
            scans: scans.into_iter().collect(),
        }
    }
}

impl IntoIterator for MemorySearch {
    type Item = Scan;
    type IntoIter = vec::IntoIter<Scan>;

    fn into_iter(self) -> Self::IntoIter {
        self.scans.into_iter()
    }
}

impl<'a> IntoIterator for &'a MemorySearch {
    type Item = &'a Scan;
    type IntoIter = slice::Iter<'a, Scan>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Index<usize> for MemorySearch {
    type Output = Scan;

    fn index(&self, index: usize) -> &Self::Output {
        &self.scans[index]
    }
}

pub struct MemoryScanSource {
    search: MemorySearch,
    index: HashMap<String, usize>,
}

impl From<MemorySearch> for MemoryScanSource {
    fn from(value: MemorySearch) -> Self {
        let index = zip(0.., value.iter())
            .filter_map(|(i, scan)| {
                scan.get_parameter("TITLE")
                    .map(|value| (UniCase::new(value).to_folded_case(), i))
            })
            .collect();

        Self {
            search: value,
            index: index,
        }
    }
}

impl ScanSource for MemoryScanSource {
    fn get_scan(&self, title: &str) -> Option<Scan> {
        let title = UniCase::new(title).to_folded_case();

        match self.index.get(&title) {
            Some(i) => Some(self.search[*i].clone()),
            None => None,
        }
    }
}
