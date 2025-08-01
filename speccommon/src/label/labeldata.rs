// SPDX-License-Identifier: MIT
use ahash::RandomState;
use std::collections::{BTreeMap, HashMap};

/// Represents a modification at a specific residue in a peptide.
#[derive(Debug, Clone)]
pub struct Modification {
    /// The position of the residue being modified.
    pub position: i32,
    /// The type of modification, as specified in a separate list of
    /// modifications.
    pub mod_index: usize,
}

/// Represents a cross-linked peptide pair.
#[derive(Debug, Clone)]
pub struct PeptidePair {
    /// The type of peptide.
    pub pep_type: i32,
    /// Position of link in alpha peptide.
    pub link_a: i32,
    /// Position of link in beta peptide.
    pub link_b: i32,
    /// The sequence of the alpha peptide.
    pub sequence_a: String,
    pub re_score: f64,
    /// The sequence of the beta peptide.
    pub sequence_b: String,
    pub evalue: f64,
    /// The list of modifications on the peptide pair.
    pub modifications: Vec<Modification>,
}

#[derive(Default)]
pub struct LabelData {
    pub reagent: String,
    pub modifications: BTreeMap<usize, String>,
    pub peptides: HashMap<String, PeptidePair, RandomState>,
}

impl LabelData {
    pub fn new() -> Self {
        Self::default()
    }
}
