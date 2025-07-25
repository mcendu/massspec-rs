use std::collections::hash_map;
// SPDX-License-Identifier: MIT
use std::collections::HashMap;
use std::ops::Index;
use std::slice;
use std::vec;

use crate::ms::Scan;

/// Represents the results of a Peptide Mass Fingerprint (PMF) or an MS/MS search.
pub struct Search {
    /// The search parameters embedded into the file.
    parameters: HashMap<String, String>,
    /// A collection of scans from the search.
    scans: Vec<Scan>,
}

impl Search {
    /// Creates a new `Search` instance.
    pub fn new() -> Self {
        Search {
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

impl<T: IntoIterator<Item = (String, String)>, U: IntoIterator<Item = Scan>> From<(T, U)> for Search {
    fn from(value: (T, U)) -> Self {
        let (params, scans) = value;
        Search {
            parameters: params.into_iter().collect(),
            scans: scans.into_iter().collect(),
        }
    }
}

impl IntoIterator for Search {
    type Item = Scan;
    type IntoIter = vec::IntoIter<Scan>;

    fn into_iter(self) -> Self::IntoIter {
        self.scans.into_iter()
    }
}

impl<'a> IntoIterator for &'a Search {
    type Item = &'a Scan;
    type IntoIter = slice::Iter<'a, Scan>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Index<usize> for Search {
    type Output = Scan;

    fn index(&self, index: usize) -> &Self::Output {
        &self.scans[index]
    }
}
