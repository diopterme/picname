//! 실제 카메라 파일 검사. samples/ 는 저장소에 없으므로 평소에는 건너뛴다.
//! TZ=Asia/Seoul cargo test --test samples -- --ignored
use std::path::Path;

use picname::format::Format;
use picname::metadata::{self, Fields};
use picname::naming::number_of;

fn build_name(fields: &Fields, stem: &str) -> String {
    Format::default().render(fields, &number_of(fields, stem))
}

/// (파일, 새 이름). 날짜·제조사·모델은 exiftool 13.65 결과와 대조했다.
const EXPECTED: [(&str, &str); 18] = [
    (
        "083A1365.CR3",
        "20261022_103336_Canon_Canon_EOS_R5_083A1365",
    ),
    ("20141026_165418.jpg", "20141026_165419_PANTECH_IM-A910K"),
    ("20150730_094323.mp4", "20150730_094327"),
    ("20160507_107.MOV", "20160507_235401_Apple_iPod_touch_107"),
    ("20170901_183738.dng", "20170901_183738_samsung_SM-G925K"),
    (
        "20190324_074028_Canon_Canon EOS 6D Mark II_0378.CR2",
        "20190324_074028_Canon_Canon_EOS_6D_Mark_II_0378",
    ),
    (
        "20250709_194704_Apple_iPhone_15_Pro_0164.heic",
        "20250709_194704_Apple_iPhone_15_Pro_0164",
    ),
    (
        "20251025_153838_SONY_ILCE-7RM4_1162.ARW",
        "20251025_153838_SONY_ILCE-7RM4_1162",
    ),
    (
        "20251027_200822_SONY_ILCE-7RM4_3785.jpg",
        "20251027_200822_SONY_ILCE-7RM4_3785",
    ),
    (
        "20260920_132300_SONY_ILCE-7RM4_01384.arw",
        "20260920_132300_SONY_ILCE-7RM4_01384",
    ),
    (
        "20261003_190344_SONY_ILCE-7RM5_00519.arw",
        "20261003_190344_SONY_ILCE-7RM5_00519",
    ),
    ("DSC01884.HIF", "20261011_105901_SONY_ILCE-7RM5_01884"),
    ("DSC03928.JPG", "20210420_124712_SONY_ILCE-7RM4_03928"),
    ("IMG_0261.PNG", "20250714_074943_0261"),
    // raw.pixls.us 의 CC0 공개 샘플
    (
        "public/DSC_0001.nef",
        "20181129_183444_NIKON_CORPORATION_NIKON_D2Xs_0001",
    ),
    (
        "public/DSC_0001.orf",
        "20251003_121649_OLYMPUS_IMAGING_CORP._SP550UZ_0001",
    ),
    (
        "public/DSC_0001.raf",
        "20251130_170021_FUJIFILM_X-T30_III_0001",
    ),
    (
        "public/DSC_0001.rw2",
        "20260915_160626_Panasonic_DC-FZ83_0001",
    ),
];

#[test]
#[ignore = "samples/ 폴더가 필요하다"]
fn real_camera_files_get_expected_names() {
    for (file, expected) in EXPECTED {
        let path = Path::new("samples").join(file);
        let fields = metadata::read(&path).unwrap_or_else(|e| panic!("{file}: {e}"));
        let stem = path.file_stem().unwrap().to_str().unwrap();
        assert_eq!(build_name(&fields, stem), expected, "{file}");
    }
}

/// 정보가 파일 끝쪽에 있는 137MB DNG. 한글 이름이라 폴더를 훑어 찾는다.
#[test]
#[ignore = "samples/ 폴더가 필요하다"]
fn enhanced_dng_keeps_its_name() {
    let path = std::fs::read_dir("samples")
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.to_string_lossy().contains("_1695-"))
        .unwrap();
    let stem = path.file_stem().unwrap().to_str().unwrap();
    assert_eq!(build_name(&metadata::read(&path).unwrap(), stem), stem);
}
