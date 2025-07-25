// SPDX-License-Identifier: MIT
use lalrpop_util::lalrpop_mod;

lalrpop_mod!(mgf, "/ms/mgf/mgf.rs");

/// Parses mass spectrometry data in MGF format.
pub use self::mgf::MgfParser;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {
        let input = r"COM=Search
BEGIN IONS
TITLE=Scan
50.0 1000.0
END IONS
";
        let parser = MgfParser::new();
        let result = parser.parse(input).unwrap();
        assert_eq!(result.get_parameter("COM"), Some("Search"));
        assert_eq!(result.len(), 1);

        let scan = &result[0];
        assert_eq!(scan.get_parameter("TITLE"), Some("Scan"));
        assert_eq!(scan.len(), 1);
        assert_eq!(scan[0].mass, 50.0);
        assert_eq!(scan[0].intensity, 1000.0);
    }
}
