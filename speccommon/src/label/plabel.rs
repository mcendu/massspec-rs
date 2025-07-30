// SPDX-License-Identifier: MIT
use lalrpop_util::lalrpop_mod;
use super::LabelData;

#[derive(Default)]
pub struct PLabel {
    pub file_path: String,
    pub label_data: LabelData,
}

impl PLabel {
    pub fn new() -> Self {
        Self::default()
    }
}

lalrpop_mod!(plabel_parser, "/label/plabel.rs");
pub use plabel_parser::PLabelParser;
