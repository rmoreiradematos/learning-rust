use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use d001_dupfind_listar::{candidates, group_by_size, list_files};
use tempfile::TempDir;

fn write(dir: &Path, rel: &str, content: &[u8]) -> PathBuf {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, content).unwrap();
    path
}

#[test]
fn t01_list_files_is_recursive_and_skips_dirs() {
    let tmp = TempDir::new().unwrap();
    write(tmp.path(), "a.txt", b"a");
    write(tmp.path(), "sub/b.txt", b"b");
    write(tmp.path(), "sub/deeper/c.txt", b"c");
    fs::create_dir_all(tmp.path().join("empty-dir")).unwrap();
    let files = list_files(tmp.path()).unwrap();
    assert_eq!(files.len(), 3);
    assert!(files.iter().all(|p| p.is_file()));
}

#[test]
fn t02_missing_root_is_an_error_not_a_panic() {
    let tmp = TempDir::new().unwrap();
    assert!(list_files(&tmp.path().join("nope")).is_err());
}

#[test]
fn t03_group_by_size() {
    let tmp = TempDir::new().unwrap();
    let a = write(tmp.path(), "a", b"12345");
    let b = write(tmp.path(), "b", b"abcde");
    let c = write(tmp.path(), "c", b"xy");
    let groups = group_by_size(vec![a, b, c]).unwrap();
    assert_eq!(groups[&5].len(), 2);
    assert_eq!(groups[&2].len(), 1);
    assert!(!groups.contains_key(&3));
}

#[test]
fn t04_candidates_ignore_unique_sizes_and_empty_files() {
    let mut groups: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    groups.insert(0, vec!["e1".into(), "e2".into()]);
    groups.insert(7, vec!["only".into()]);
    groups.insert(3, vec!["a".into(), "b".into()]);
    assert_eq!(candidates(&groups), vec![(3, 2)]);
}

#[test]
fn t05_candidates_sorted_by_potential_waste_desc() {
    let mut groups: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    groups.insert(10, vec!["a".into(), "b".into()]); // até 10 bytes a mais
    groups.insert(4, vec!["c".into(), "d".into(), "e".into(), "f".into()]); // até 12
    groups.insert(100, vec!["g".into(), "h".into()]); // até 100
    assert_eq!(candidates(&groups), vec![(100, 2), (4, 4), (10, 2)]);
}
