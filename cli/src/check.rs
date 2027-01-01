//! Runs every parser on a game folder, and lists what could not be read.

use std::{
    collections::BTreeMap,
    fmt::Display,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    sync::{Mutex, atomic::{AtomicUsize, Ordering}},
};

use project_wormhole_ba2::archive::BA2Archive;
use project_wormhole_bgsm::{BGEM, BGSM};
use project_wormhole_es::{es::{check::check_plugin, es_object::parse_es_objects, full::ESFull}, prelude::Parse};
use project_wormhole_nif::{nif_block::NifBlock, nif_header::NifHeader};
use rayon::prelude::*;

// ================================================================================

/// How often each problem was found, and the first file that had it
#[derive(Default)]
struct Problems(Mutex<BTreeMap<String, (usize, String)>>);

impl Problems {
    fn add(&self, problem: impl Display, file: impl Display) {
        self.0.lock().unwrap().entry(problem.to_string())
            .and_modify(|(count, _)| *count += 1)
            .or_insert_with(|| (1, file.to_string()));
    }

    /// Run a parser, and report a panic instead of stopping
    fn catch<T>(&self, what: &str, file: &str, parser: impl FnOnce() -> T) -> Option<T> {
        match catch_unwind(AssertUnwindSafe(parser)) {
            Ok(result) => Some(result),
            Err(_) => {
                self.add(format!("{what}: PANIC"), file);
                None
            }
        }
    }

    fn print(&self) -> usize {
        let problems = self.0.lock().unwrap();
        let mut sorted: Vec<_> = problems.iter().collect();
        sorted.sort_by_key(|(_, (count, _))| std::cmp::Reverse(*count));
        for (problem, (count, example)) in sorted {
            println!("  {count:>8}  {problem}  (first in {example})");
        }
        problems.len()
    }
}

#[derive(Default)]
struct Counts {
    archives: AtomicUsize,
    files: AtomicUsize,
    nifs: AtomicUsize,
    materials: AtomicUsize,
}

// ================================================================================

fn has_extension(path: &str, extensions: &[&str]) -> bool {
    path.rsplit_once('.').is_some_and(|(_, e)| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// Every file below `dir`
fn find_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            find_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    out.sort();
    Ok(())
}

// ================================================================================

fn check_one_plugin(path: &Path, problems: &Problems) {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let data = match std::fs::read(path) {
        Ok(data) => data,
        Err(e) => return problems.add(format!("plugin: {e}"), &name),
    };

    match problems.catch("plugin", &name, || check_plugin(&data).map_err(|_| ())) {
        Some(Ok(report)) => {
            println!("{name}: {} records, {} fields", report.records, report.fields);
            for ((record, field, check), problem) in &report.problems {
                println!("  {:>8}  {record}.{field}: {check:?}  (first: {} bytes)", problem.count, problem.example_size);
            }
            for (record, count) in &report.undefined_records {
                println!("  {count:>8}  {record}: no definition");
            }
            for (record, count) in &report.broken_records {
                problems.add(format!("plugin: {count} broken {record} records"), &name);
            }
        }
        Some(Err(())) => problems.add("plugin: the group structure could not be read", &name),
        None => {}
    }

    // One after the other, because each result can take several GB
    if let Some(Err(())) = problems.catch("plugin objects", &name, || parse_es_objects(&data).map(drop).map_err(|_| ())) {
        problems.add("plugin objects: error", &name);
    }
    if let Some(Err(())) = problems.catch("ESFull", &name, || ESFull::parse_mt(&data).map(drop).map_err(|_| ())) {
        problems.add("ESFull: error", &name);
    }
}

// ================================================================================

fn check_nif(name: &str, data: &[u8], problems: &Problems) {
    let Ok((mut data, header)) = NifHeader::parse(data) else {
        return problems.add("NIF: the header could not be read", name);
    };

    for index in 0..header.block_count as usize {
        let (Ok(type_), Ok(size)) = (header.get_block_type(index), header.get_block_size(index)) else {
            return problems.add("NIF: invalid block index", name);
        };
        let Some((raw, rest)) = data.split_at_checked(size as usize) else {
            return problems.add("NIF: a block is larger than the file", name);
        };
        data = rest;

        match NifBlock::parse(raw, type_.to_string()) {
            Ok((_, NifBlock::Unhandled { .. })) if NifBlock::is_defined(type_) => problems.add(format!("NIF {type_}: does not match its definition"), name),
            Ok((_, NifBlock::Unhandled { .. })) => problems.add(format!("NIF {type_}: no definition"), name),
            Ok((rest, _)) if !rest.is_empty() => problems.add(format!("NIF {type_}: unused bytes"), name),
            Ok(_) => {}
            Err(_) => problems.add(format!("NIF {type_}: error"), name),
        }
    }
}

fn check_material(name: &str, data: &[u8], problems: &Problems) {
    let type_ = String::from_utf8_lossy(data.get(..4).unwrap_or_default()).to_string();
    let version = data.get(4..8).map_or(0, |v| u32::from_le_bytes(v.try_into().unwrap()));

    let rest = if type_ == "BGEM" {
        BGEM::parse(data).map(|(rest, _)| rest.len()).map_err(|_| ())
    } else {
        BGSM::parse(data).map(|(rest, _)| rest.len()).map_err(|_| ())
    };

    match rest {
        Ok(0) => {}
        Ok(_) => problems.add(format!("{type_:?} version {version}: unused bytes"), name),
        Err(()) => problems.add(format!("{type_:?} version {version}: error"), name),
    }
}

/// Meshes and materials. Other files are only counted.
fn check_file(name: &str, data: &[u8], problems: &Problems, counts: &Counts) {
    counts.files.fetch_add(1, Ordering::Relaxed);
    if has_extension(name, &["nif", "bto", "btr"]) {
        counts.nifs.fetch_add(1, Ordering::Relaxed);
        problems.catch("NIF", name, || check_nif(name, data, problems));
    } else if has_extension(name, &["bgsm", "bgem"]) {
        counts.materials.fetch_add(1, Ordering::Relaxed);
        problems.catch("material", name, || check_material(name, data, problems));
    }
}

fn check_archive(path: &Path, problems: &Problems, counts: &Counts) {
    let name = path.display().to_string();
    let mut archive = match problems.catch("BA2", &name, || BA2Archive::open(&name)) {
        Some(Ok(archive)) => archive,
        Some(Err(e)) => return problems.add(format!("BA2: {e}"), &name),
        None => return,
    };
    counts.archives.fetch_add(1, Ordering::Relaxed);

    let files: Vec<String> = archive.files.keys().cloned().collect();
    for file in files {
        match problems.catch("BA2 file", &file, || archive.read_file(&file)) {
            Some(Ok(data)) => check_file(&file, &data, problems, counts),
            Some(Err(e)) => problems.add(format!("BA2 file: {e}"), format!("{file} in {name}")),
            None => {}
        }
    }
}

// ================================================================================

/// Returns how many kinds of problems were found, without fields and records that have no or a wrong definition
pub fn check(dir: &Path) -> std::io::Result<usize> {
    let mut files = Vec::new();
    find_files(dir, &mut files)?;

    let (problems, counts) = (Problems::default(), Counts::default());
    let of_type = |extensions: &[&str]| -> Vec<&PathBuf> {
        files.iter().filter(|f| has_extension(&f.to_string_lossy(), extensions)).collect()
    };

    println!("Plugins");
    for path in of_type(&["esm", "esp", "esl"]) {
        check_one_plugin(path, &problems);
    }

    of_type(&["ba2"]).par_iter().for_each(|path| check_archive(path, &problems, &counts));
    of_type(&["nif", "bto", "btr", "bgsm", "bgem"]).par_iter().for_each(|path| {
        let name = path.display().to_string();
        match std::fs::read(path) {
            Ok(data) => check_file(&name, &data, &problems, &counts),
            Err(e) => problems.add(format!("file: {e}"), &name),
        }
    });

    println!("\nArchives: {}, files: {}, meshes: {}, materials: {}",
        counts.archives.load(Ordering::Relaxed), counts.files.load(Ordering::Relaxed),
        counts.nifs.load(Ordering::Relaxed), counts.materials.load(Ordering::Relaxed));
    println!("\nProblems");
    let count = problems.print();
    if count == 0 {
        println!("  None");
    }
    Ok(count)
}
