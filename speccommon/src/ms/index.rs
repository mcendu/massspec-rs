// SPDX-License-Identifier: MIT
use std::{collections::HashMap, ops::Deref};
use unicase::UniCase;

use crate::ms::Scan;

/// Indexes a collection of scans by a specific scan-local parameter.
pub struct ScanIndex<'a> {
    parameter: String,
    index: HashMap<UniCase<&'a str>, &'a Scan>,
}

impl<'a> ScanIndex<'a> {
    /// Create an index on the specified local parameter of a collection of scans.
    pub fn new<T: IntoIterator<Item = &'a Scan>>(parameter: &str, scans: T) -> Self {
        ScanIndex {
            parameter: parameter.to_string(),
            index: scans
                .into_iter()
                .filter_map(|scan| scan
                    .get_parameter(&parameter)
                    .map(|value| (UniCase::new(value), scan)))
                .collect(),
        }
    }

    /// Get the indexed parameter name.
    pub fn parameter(&self) -> &str {
        &self.parameter
    }
}

impl<'a> Deref for ScanIndex<'a> {
    type Target = HashMap<UniCase<&'a str>, &'a Scan>;

    fn deref(&self) -> &Self::Target {
        &self.index
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ms::Peak;

    #[test]
    fn test_index() {
        let scans = [
            Scan::from((
                [("TITLE".to_string(), "SCAN_1".to_string())],
                [Peak::from((10.0, 1000.0))],
            )),
            Scan::from((
                [("TITLE".to_string(), "SCAN_2".to_string())],
                [Peak::from((20.0, 2000.0))],
            )),
            Scan::from((
                [("TITLE".to_string(), "SCAN_3".to_string())],
                [Peak::from((30.0, 3000.0))],
            )),
        ];

        let index = ScanIndex::new("TITLE", scans.iter());
        assert_eq!(index.get(&UniCase::new("SCAN_1")).unwrap()[0], Peak::from((10.0, 1000.0)));
        assert_eq!(index.get(&UniCase::new("SCAN_2")).unwrap()[0], Peak::from((20.0, 2000.0)));
        assert_eq!(index.get(&UniCase::new("SCAN_3")).unwrap()[0], Peak::from((30.0, 3000.0)));
        assert!(index.get(&UniCase::new("NONEXISTENT")).is_none());
    }
}
