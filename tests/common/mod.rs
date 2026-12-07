use std::fs;
use std::path::{Path, PathBuf};

/// 날짜·제조사·모델만 든 최소 TIFF. ARW·DNG 와 구조가 같다.
pub fn tiff_bytes(date: &str, make: &str, model: &str) -> Vec<u8> {
    const IFD0: u32 = 8;
    const EXIF: u32 = IFD0 + 2 + 3 * 12 + 4;
    const DATA: u32 = EXIF + 2 + 12 + 4;
    let [make, model, date] = [make, model, date].map(|s| format!("{s}\0\0\0\0\0").into_bytes());
    let entry = |tag: u16, kind: u16, count: usize, value: u32| {
        let mut e = Vec::new();
        e.extend(tag.to_le_bytes());
        e.extend(kind.to_le_bytes());
        e.extend((count as u32).to_le_bytes());
        e.extend(value.to_le_bytes());
        e
    };
    let model_at = DATA + make.len() as u32;
    let date_at = model_at + model.len() as u32;
    [
        b"II*\0".to_vec(),
        IFD0.to_le_bytes().to_vec(),
        3u16.to_le_bytes().to_vec(),
        entry(0x010F, 2, make.len(), DATA),
        entry(0x0110, 2, model.len(), model_at),
        entry(0x8769, 4, 1, EXIF),
        vec![0; 4],
        1u16.to_le_bytes().to_vec(),
        entry(0x9003, 2, date.len(), date_at),
        vec![0; 4],
        make,
        model,
        date,
    ]
    .concat()
}

/// 2023-10-22 21:04:40, SONY ILCE-7RM4 로 찍은 파일을 만든다.
#[allow(dead_code)]
pub fn sony(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(
        &path,
        tiff_bytes("2023:10:22 21:04:40", "SONY", "ILCE-7RM4"),
    )
    .unwrap();
    path
}

#[allow(dead_code)]
pub fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}
