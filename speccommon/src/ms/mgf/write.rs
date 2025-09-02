// SPDX-License-Identifier: MIT

use std::io::{self, Write};

use crate::ms::MemorySearch;
use crate::ms::Peak;

pub trait WriteMgf {
    fn write_mgf<T: Write>(&self, writer: T) -> io::Result<()>;
}

impl WriteMgf for MemorySearch {
    fn write_mgf<T: Write>(&self, mut writer: T) -> io::Result<()> {
        for (k, v) in self.iter_parameters() {
            write!(writer, "{}={}\n", k, v)?;
        }

        for scan in self {
            write!(writer, "\nBEGIN IONS\n")?;
            for (k, v) in scan.iter_parameters() {
                write!(writer, "{}={}\n", k, v)?;
            }
            for Peak { mass, intensity } in scan {
                write!(writer, "{} {}\n", mass, intensity)?;
            }
            write!(writer, "END IONS\n")?;
        }

        Ok(())
    }
}
