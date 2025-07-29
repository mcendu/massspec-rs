// SPDX-License-Identifier: MIT
use ini::Ini;
use std::slice;
use std::ops::Index;
use std::io::{self, Read};

pub struct LabellingInfo {
    pub filename: String,
    spectrums: Vec<String>,
}

impl LabellingInfo {
    fn new() -> Self {
        LabellingInfo {
            filename: String::new(),
            spectrums: vec![],
        }
    }

    pub fn read_from<R: Read>(mut reader: R) -> Result<Self, ini::Error> {
        let ini = Ini::read_from(&mut reader)?;

        let mut info = LabellingInfo::new();
        let filename = ini
            .get_from(Some("FilePath"), "File_Path")
            .map(|s| s.to_string());
        if filename.is_none() {
            return Err(ini::Error::Io(io::Error::from(io::ErrorKind::InvalidData)));
        }
        info.filename = filename.unwrap();

        for (section, properties) in ini.iter() {
            let section = section.unwrap_or("");
            if section.starts_with("Spectrum") {
                if let Some(name) = properties.get("name") {
                    info.spectrums.push(name.to_string());
                }
            }
        }

        Ok(info)
    }

    pub fn len(&self) -> usize {
        self.spectrums.len()
    }

    pub fn iter(&self) -> slice::Iter<String> {
        self.spectrums.iter()
    }
}

impl Index<usize> for LabellingInfo {
    type Output = String;

    fn index(&self, index: usize) -> &Self::Output {
        &self.spectrums[index]
    }
}

impl IntoIterator for LabellingInfo {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.spectrums.into_iter()
    }
}

impl<'a> IntoIterator for &'a LabellingInfo {
    type Item = &'a String;
    type IntoIter = slice::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let input = r#"[FilePath]
File_Path=foo.mgf
[Spectrum1]
name=Bar
"#;
        let info = LabellingInfo::read_from(input.as_bytes()).unwrap();
        assert_eq!(info.filename, "foo.mgf");
        assert_eq!(info.len(), 1);
        assert_eq!(info[0], "Bar");
    }
}
