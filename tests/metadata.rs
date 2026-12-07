mod common;

use std::fs;

use picname::metadata::{Fields, read};

#[test]
fn reads_tiff_based_raw() {
    let dir = tempfile::tempdir().unwrap();
    let fields = read(&common::sony(dir.path(), "a.arw")).unwrap();
    assert_eq!(fields.date.unwrap().to_string(), "2023-10-22 21:04:40");
    assert_eq!(
        (fields.make.as_str(), fields.model.as_str()),
        ("SONY", "ILCE-7RM4")
    );
}

#[test]
fn reads_rw2_and_orf_which_use_other_magic_numbers() {
    let dir = tempfile::tempdir().unwrap();
    for (name, magic) in [("a.rw2", b"IIU\0"), ("a.orf", b"IIRO")] {
        let mut bytes = common::tiff_bytes("2023:10:22 21:04:40", "Maker", "Model X");
        bytes[..4].copy_from_slice(magic);
        let path = dir.path().join(name);
        fs::write(&path, bytes).unwrap();
        assert_eq!(read(&path).unwrap().model, "Model_X");
    }
}

#[test]
fn invalid_date_is_none_but_make_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.dng");
    fs::write(
        &path,
        common::tiff_bytes("0000:00:00 00:00:00", "SONY", "X"),
    )
    .unwrap();
    let expected = Fields {
        date: None,
        make: "SONY".into(),
        model: "X".into(),
    };
    assert_eq!(read(&path).unwrap(), expected);
}

#[test]
fn empty_and_truncated_files_are_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.jpg");
    fs::write(&path, "").unwrap();
    assert!(read(&path).is_err());
    let path = dir.path().join("a.arw");
    fs::write(
        &path,
        &common::tiff_bytes("2023:10:22 21:04:40", "SONY", "X")[..30],
    )
    .unwrap();
    assert!(read(&path).is_err());
}

#[test]
fn jpeg_without_exif_has_empty_fields() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.jpg");
    let header = b"\xFF\xD8\xFF\xE0\0\x10JFIF\0\x01\x01\0\0\x01\0\x01\0\0\xFF\xDA\0\x02";
    // nom-exif 는 형식을 알아낼 때 앞부분을 넉넉히 읽으므로 실제 사진처럼 본문을 채운다.
    fs::write(&path, [&header[..], &[0; 512], b"\xFF\xD9"].concat()).unwrap();
    assert_eq!(read(&path).unwrap(), Fields::default());
}

#[test]
fn raw_filled_with_zeros_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.arw");
    fs::write(&path, [&b"II*\0\x08\0\0\0"[..], &[0; 512]].concat()).unwrap();
    assert!(read(&path).is_err());
}
