// SPDX-License-Identifier: MIT
use std::collections::hash_map;
use std::collections::HashMap;
use std::ops::Index;
use std::slice;
use std::vec;

use crate::ms::Peak;

/// A single peak list from a Peptide Mass Fingerprint (PMF) or an MS/MS
/// search.
#[derive(Clone)]
pub struct Scan {
    /// The local search parameters of the scan.
    parameters: HashMap<String, String>,
    /// The peak list proper.
    data: Vec<Peak>,
}

impl Scan {
    /// Creates a new `Scan` instance.
    pub fn new() -> Self {
        Scan {
            parameters: HashMap::new(),
            data: Vec::new(),
        }
    }

    /// Gets a scan local parameter.
    pub fn get_parameter(&self, key: &str) -> Option<&str> {
        self.parameters.get(key).map(|s| s.as_str())
    }

    /// Sets a scan local parameter.
    pub fn set_parameter(&mut self, key: &str, value: &str) {
        self.parameters.insert(key.to_string(), value.to_string());
    }

    pub fn iter_parameters(&self) -> hash_map::Iter<'_, String, String> {
        self.parameters.iter()
    }

    /// Gets the number of peaks in the scan.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Pushes a new peak to the scan.
    pub fn push(&mut self, peak: Peak) {
        self.data.push(peak);
    }

    /// Gets an iterator over the peaks in the scan.
    pub fn iter(&self) -> slice::Iter<Peak> {
        self.data.iter()
    }
}

impl<T: IntoIterator<Item = (String, String)>, U: IntoIterator<Item = Peak>> From<(T, U)> for Scan {
    fn from(value: (T, U)) -> Self {
        let (params, data) = value;
        Scan {
            parameters: params.into_iter().collect(),
            data: data.into_iter().collect(),
        }
    }
}

impl IntoIterator for Scan {
    type Item = Peak;
    type IntoIter = vec::IntoIter<Peak>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}

impl<'a> IntoIterator for &'a Scan {
    type Item = &'a Peak;
    type IntoIter = slice::Iter<'a, Peak>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Index<usize> for Scan {
    type Output = Peak;

    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from() {
        let params = [("name".to_string(), "example".to_string())];
        let peaks = [Peak {
            mass: 100.0,
            intensity: 50.0,
        }];
        let scan = Scan::from((params, peaks));

        assert_eq!(scan.get_parameter("name"), Some("example"));
        assert_eq!(scan.get_parameter("nonexistent"), None);
        assert_eq!(scan.len(), 1);
        assert_eq!(scan[0].mass, 100.0);
        assert_eq!(scan[0].intensity, 50.0);
    }

    #[test]
    fn test_scan_push() {
        let mut scan = Scan::new();
        scan.push(Peak {
            mass: 200.0,
            intensity: 75.0,
        });
        assert_eq!(scan.len(), 1);
        assert_eq!(scan[0].mass, 200.0);
        assert_eq!(scan[0].intensity, 75.0);
    }
}
