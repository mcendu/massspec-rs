// SPDX-License-Identifier: MIT
use crate::ms::Scan;

/// A collection of scans that can be indexed by title.
pub trait ScanSource {
    /// Get a scan by its title.
    fn get_scan(&self, title: &str) -> Option<Scan>;
}