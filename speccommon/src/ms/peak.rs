// SPDX-License-Identifier: MIT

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

impl From<(f32, f32)> for Peak {
    fn from(tuple: (f32, f32)) -> Self {
        let (mass, intensity) = tuple;
        Peak {
            mass,
            intensity,
        }
    }
}
