// SPDX-License-Identifier: MIT
use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, stdout};
use std::process::exit;

use clap::Parser;
use speccommon::ms::mgf::MgfParser;
use speccommon::ms::mgf::WriteMgf;
use speccommon::label::{PLabel, PLabelParser};
use speccommon::ms::{ScanIndex, Search};
use unicase::UniCase;

#[derive(Parser, Debug)]
struct Args {
    files: Vec<String>,
}

struct Program {
    combined_search: Search,
    mgf_parser: MgfParser,
    known: HashSet<(String, String)>,
}

fn extract(program: &mut Program, info: &PLabel) {
    let combined = &mut program.combined_search;
    let mgf_parser = &mut program.mgf_parser;
    let known = &mut program.known;

    let path = &info.file_path;
    let mut mgfsrc = String::new();
    let _ = File::open(&path)
        .map(|mut f| f.read_to_string(&mut mgfsrc))
        .unwrap_or_else(|e| {
            eprintln!("Cannot open MGF file {}: {}", path, e);
            exit(1);
        });
    let search = mgf_parser.parse(&mgfsrc).unwrap_or_else(|e| {
        eprintln!("Failed to parse MGF file {}: {}", path, e);
        exit(1);
    });

    let com = search.get_parameter("COM").unwrap_or("");
    let index = ScanIndex::new("TITLE", search.iter());

    for i in info.label_data.peptides.keys().map(|k| k.as_str()) {
        let scan = index.get(&UniCase::new(i)).clone();
        match scan {
            Some(scan) => {
                let scan = *scan;
                let title = scan.get_parameter("TITLE").unwrap();
                let cache_key = (com.to_string(), title.to_string());
                if !known.contains(&cache_key) {
                    known.insert(cache_key);
                    combined.push(scan.clone());
                }
            },
            None => {
                eprintln!("Scan {} not found in {}", i, path);
            },
        }
    }
}

fn main() {
    let mut program = Program {
        combined_search: Search::new(),
        mgf_parser: MgfParser::new(),
        known: HashSet::new(),
    };
    let args = Args::parse();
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
    }

    program
        .combined_search
        .write_mgf(stdout())
        .expect("Failed to write MGF output");
}
