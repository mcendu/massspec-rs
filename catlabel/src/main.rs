// SPDX-License-Identifier: MIT
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Read, Write, stdout};
use std::process::exit;

use clap::Parser;
use speccommon::label::{LabelData, PLabel, PLabelParser};
use speccommon::ms::mgf::MgfParser;
use speccommon::ms::mgf::WriteMgf;
use speccommon::ms::pf2::Pf2Search;
use speccommon::ms::{MemoryScanSource, MemorySearch, ScanSource};
use unicase::UniCase;

#[derive(Parser, Debug)]
#[command(version, about = "Concatenates pLabel files.")]
struct Args {
    #[arg(short, long, help = "Output merged MGF to specified path")]
    mgf: Option<String>,

    #[arg(help = "pLabel files to concatenate")]
    files: Vec<String>,
}

struct Program {
    combined_search: MemorySearch,
    combined_label: LabelData,
    mgf_parser: MgfParser,
    known: HashSet<String>,
    mgf_out: Option<String>,
}

fn output_plabel<W: Write>(info: &PLabel, mut writer: W) -> io::Result<()> {
    writeln!(writer, "[FilePath]")?;
    writeln!(writer, "File_Path={}", info.file_path)?;
    writeln!(writer)?;

    let label_data = &info.label_data;

    writeln!(writer, "[Modifications]")?;
    for (i, modification) in label_data.modifications.iter() {
        writeln!(writer, "{}={}", i, modification)?;
    }
    writeln!(writer)?;

    writeln!(writer, "[xlink]")?;
    writeln!(writer, "xlink={}", label_data.reagent)?;
    writeln!(writer)?;

    writeln!(writer, "[Total]")?;
    writeln!(writer, "total={}", label_data.peptides.len())?;
    writeln!(writer)?;

    for ((name, pep1), i) in label_data.peptides.iter().zip(1..) {
        writeln!(writer, "[Spectrum{}]", i)?;
        writeln!(writer, "name={}", name)?;

        write!(
            writer,
            "pep1={} {} {} {} {} {} {}",
            pep1.pep_type,
            pep1.link_a,
            pep1.link_b,
            &pep1.sequence_a,
            pep1.re_score,
            &pep1.sequence_b,
            pep1.evalue
        )?;
        for i in pep1.modifications.iter() {
            write!(writer, "{},{}", i.position, i.mod_index)?;
        }

        writeln!(writer)?;
    }

    Ok(())
}

fn append_label(dst: &mut LabelData, src: &LabelData) {
    // update metadata
    dst.reagent = src.reagent.clone();

    // merge modification index
    let last_index = dst
        .modifications
        .last_key_value()
        .map(|(k, _)| k.clone())
        .unwrap_or(0);

    for (i, s) in &src.modifications {
        dst.modifications.insert(i + last_index, s.to_string());
    }

    for (name, pep1) in &src.peptides {
        if dst.peptides.contains_key(name) {
            continue;
        }

        let mut pep1 = (*pep1).clone();
        for i in &mut pep1.modifications {
            i.mod_index += last_index;
        }

        dst.peptides.insert(name.clone(), pep1);
    }
}

fn extract(program: &mut Program, info: &PLabel) {
    let combined = &mut program.combined_search;
    let mgf_parser = &mut program.mgf_parser;
    let known = &mut program.known;

    let path = &info.file_path;
    let mut f = File::open(&path).unwrap_or_else(|e| {
        eprintln!("Cannot open file {}: {}", path, e);
        exit(1)
    });

    let search = if path.ends_with(".pf2") {
        Box::new(Pf2Search::try_new(&f).unwrap_or_else(|e| {
            eprintln!("Cannot open file {} as PF2: {}", path, e);
            exit(1)
        })) as Box<dyn ScanSource>
    } else {
        let mut mgfsrc = String::new();
        let _ = f.read_to_string(&mut mgfsrc).unwrap_or_else(|e| {
            eprintln!("Cannot open MGF file {}: {}", path, e);
            exit(1)
        });
        Box::new(MemoryScanSource::from(
            mgf_parser.parse(&mgfsrc).unwrap_or_else(|e| {
                eprintln!("Failed to parse MGF file {}: {}", path, e);
                exit(1)
            }),
        )) as Box<dyn ScanSource>
    };

    for i in info.label_data.peptides.keys().map(|k| k.as_str()) {
        let scan = search.get_scan(&UniCase::new(i)).clone();
        match scan {
            Some(scan) => {
                let title = scan.get_parameter("TITLE").unwrap();
                if !known.contains(title) {
                    known.insert(String::from(title));
                    combined.push(scan.clone());
                }
            }
            None => {
                eprintln!("Scan {} not found in {}", i, path);
            }
        }
    }
}

fn main() {
    let args = Args::parse();
    let mut program = Program {
        combined_search: MemorySearch::new(),
        combined_label: LabelData::new(),
        mgf_parser: MgfParser::new(),
        known: HashSet::new(),
        mgf_out: args.mgf,
    };
    let plabel_parser = PLabelParser::new();

    for f in &args.files {
        let mut file = File::open(f).unwrap_or_else(|e| {
            eprintln!("Failed to open file {}: {}", f, e);
            exit(1);
        });
        let mut buf = String::default();
        file.read_to_string(&mut buf).unwrap_or_else(|e| {
            eprintln!("Failed to read file {}: {}", f, e);
            exit(1);
        });
        let info = plabel_parser.parse(&buf).unwrap_or_else(|e| {
            eprintln!("Failed to parse file {}: {}", f, e);
            exit(1);
        });

        extract(&mut program, &info);
        append_label(&mut program.combined_label, &info.label_data);
    }

    if let Some(mgf_out) = &program.mgf_out {
        let out = File::create(mgf_out);
        if let Err(e) = out {
            eprintln!("cannot write MGF output to {}: {}", mgf_out, e);
        } else {
            program
                .combined_search
                .write_mgf(out.unwrap())
                .unwrap_or_else(|e| {
                    eprintln!("cannot write MGF output to {}: {}", mgf_out, e);
                });
        }
    }

    output_plabel(
        &PLabel {
            file_path: match program.mgf_out {
                Some(path) => path,
                None => "unknown.mgf".to_string(),
            },
            label_data: program.combined_label,
        },
        stdout(),
    )
    .unwrap_or_else(|e| {
        eprintln!("Cannot produce combined PLabel file: {}", e);
    });
}
