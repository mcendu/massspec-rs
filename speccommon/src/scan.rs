// SPDX-License-Identifier: MIT
use std::collections::HashMap;
use std::ops::Index;
use std::slice;
use std::vec;

/// Represents a peak in a scan, consisting of a peptide mass value and
/// a peak area or intensity.
#[repr(C)]
#[derive(Debug, PartialEq, PartialOrd, Clone, Copy)]
pub struct Peak {
    /// The mass of the fragment.
    pub mass: f32,
    /// The area or intensity of the peak.
    pub intensity: f32,
}

/// A single peak list from a Peptide Mass Fingerprint (PMF) or an MS/MS
/// search.
pub struct Scan {
    /// The local search parameters of the scan.
    parameters: HashMap<String, String>,
    /// The peak list proper.
    data: Vec<Peak>,
}

impl Scan {
    /// Creates a new `Scan` instance with the given search parameters and data.
    pub fn new<T: IntoIterator<Item = (String, String)>, U: IntoIterator<Item = Peak>>(
        params: T,
        data: U,
    ) -> Self {
        Scan {
            parameters: params.into_iter().collect(),
            data: data.into_iter().collect(),
        }
    }

    /// Gets a scan local parameter.
    pub fn get_parameter(&self, key: &str) -> Option<&str> {
        self.parameters.get(key).and_then(|s| Some(s.as_str()))
    }

    /// Sets a scan local parameter.
    pub fn set_parameter(&mut self, key: &str, value: &str) {
        self.parameters.insert(key.to_string(), value.to_string());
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

impl IntoIterator for Scan {
    type Item = Peak;
    type IntoIter = vec::IntoIter<Peak>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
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
    fn test_scan_creation() {
        let params = [("name".to_string(), "example".to_string())];
        let peaks = [Peak { mass: 100.0, intensity: 50.0 }];
        let scan = Scan::new(params, peaks);
        assert_eq!(scan.get_parameter("name"), Some("example"));
        assert_eq!(scan.get_parameter("nonexistent"), None);
        assert_eq!(scan.len(), 1);
        assert_eq!(scan[0].mass, 100.0);
        assert_eq!(scan[0].intensity, 50.0);
    }

    #[test]
    fn test_scan_push() {
        let mut scan = Scan::new([], []);
        scan.push(Peak { mass: 200.0, intensity: 75.0 });
        assert_eq!(scan.len(), 1);
        assert_eq!(scan[0].mass, 200.0);
        assert_eq!(scan[0].intensity, 75.0);
    }
}
