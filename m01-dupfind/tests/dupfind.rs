use std::fs;
use std::path::{Path, PathBuf};

use m01_dupfind::{find_duplicates, group_by_size, hash_file, list_files, wasted_bytes};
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
    let mut files = list_files(tmp.path()).unwrap();
    files.sort();
    assert_eq!(files.len(), 3);
    assert!(files.iter().all(|p| p.is_file()));
}

#[test]
fn t02_group_by_size() {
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
fn t03_hash_known_value() {
    let tmp = TempDir::new().unwrap();
    let f = write(tmp.path(), "abc", b"abc");
    assert_eq!(
        hash_file(&f).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn t04_hash_large_file_streaming() {
    let tmp = TempDir::new().unwrap();
    let big = vec![7u8; 3 * 1024 * 1024 + 17];
    let f1 = write(tmp.path(), "big1", &big);
    let f2 = write(tmp.path(), "big2", &big);
    assert_eq!(hash_file(&f1).unwrap(), hash_file(&f2).unwrap());
    assert_eq!(hash_file(&f1).unwrap().len(), 64);
}

#[test]
fn t05_same_size_different_content_is_not_duplicate() {
    let tmp = TempDir::new().unwrap();
    write(tmp.path(), "x", b"aaaa");
    write(tmp.path(), "y", b"bbbb");
    assert!(find_duplicates(tmp.path()).unwrap().is_empty());
}

#[test]
fn t06_finds_groups_sorted() {
    let tmp = TempDir::new().unwrap();
    let a1 = write(tmp.path(), "photos/a.jpg", b"PHOTO-A");
    let a2 = write(tmp.path(), "backup/a-copy.jpg", b"PHOTO-A");
    let a3 = write(tmp.path(), "z.jpg", b"PHOTO-A");
    let b1 = write(tmp.path(), "doc1.pdf", b"PDF-B-CONTENT");
    let b2 = write(tmp.path(), "old/doc1.pdf", b"PDF-B-CONTENT");
    write(tmp.path(), "unique.txt", b"only one");

    let groups = find_duplicates(tmp.path()).unwrap();
    let mut ga = vec![a1, a2, a3];
    ga.sort();
    let mut gb = vec![b1, b2];
    gb.sort();
    let mut expected = vec![ga, gb];
    expected.sort();
    assert_eq!(groups, expected);
}

#[test]
fn t07_empty_files_are_ignored() {
    let tmp = TempDir::new().unwrap();
    write(tmp.path(), "e1", b"");
    write(tmp.path(), "e2", b"");
    assert!(find_duplicates(tmp.path()).unwrap().is_empty());
}

#[test]
fn t08_wasted_bytes() {
    let tmp = TempDir::new().unwrap();
    write(tmp.path(), "a", b"0123456789");
    write(tmp.path(), "b", b"0123456789");
    write(tmp.path(), "c", b"0123456789");
    write(tmp.path(), "d", b"xyz");
    write(tmp.path(), "e", b"xyz");
    let groups = find_duplicates(tmp.path()).unwrap();
    assert_eq!(wasted_bytes(&groups).unwrap(), 10 * 2 + 3);
}

#[test]
fn t09_missing_root_is_an_error_not_a_panic() {
    let tmp = TempDir::new().unwrap();
    let missing = tmp.path().join("does-not-exist");
    assert!(find_duplicates(&missing).is_err());
}
