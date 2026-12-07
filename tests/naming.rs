use chrono::NaiveDateTime;
use picname::format::Format;
use picname::metadata::Fields;
use picname::naming::number_of;

const FORMATS: [&str; 5] = [
    "{date}_{make}_{model}_{number}",
    "{date}_{number}",
    "{number}_{date}",
    "{make} {model}-{date}-{number}",
    "{model}_{number}_{date}_{make}",
];

fn fields(date: &str, make: &str, model: &str) -> Fields {
    Fields {
        date: NaiveDateTime::parse_from_str(date, "%Y%m%d_%H%M%S").ok(),
        make: make.into(),
        model: model.into(),
    }
}

fn build(format: &str, fields: &Fields, stem: &str) -> String {
    let format: Format = format.parse().unwrap();
    format.render(fields, &number_of(fields, stem))
}

/// 새 이름이 기대와 같고, 그 이름을 다시 넣어도 변하지 않아야 한다.
fn check(fields: &Fields, stem: &str, expected: &str) {
    let build_name = |stem: &str| build(FORMATS[0], fields, stem);
    assert_eq!(build_name(stem), expected);
    assert_eq!(build_name(expected), expected, "재실행하면 이름이 달라짐");
}

#[test]
fn camera_names_keep_number_and_edit_suffix() {
    let sony = fields("20231022_210440", "SONY", "ILCE-7RM4");
    let p = "20231022_210440_SONY_ILCE-7RM4";
    check(&sony, "IMG1142-HDR", &format!("{p}_1142-HDR"));
    check(&sony, "IMG_0123", &format!("{p}_0123"));
    check(&sony, "IMG1142-2", &format!("{p}_1142-2"));
    check(&sony, "onlyLetters", p);
}

#[test]
fn missing_fields_leave_no_extra_underscore() {
    check(
        &fields("20231022_210440", "SONY", ""),
        "IMG1142",
        "20231022_210440_SONY_1142",
    );
    check(
        &fields("", "SONY", "X100"),
        "DSC1",
        "UnknownDate_SONY_X100_1",
    );
    check(&fields("", "SONY", "X100"), "abc", "UnknownDate_SONY_X100");
    check(
        &fields("", "", ""),
        "20170901_183738",
        "UnknownDate_20170901_183738",
    );
}

#[test]
fn date_already_in_name_is_not_repeated() {
    let phone = fields("20170901_183738", "samsung", "SM-G925K");
    let p = "20170901_183738_samsung_SM-G925K";
    check(&phone, "20170901_183738", p);
    check(&phone, "20170901_183738-HDR", &format!("{p}_HDR"));
    check(
        &fields("20261011_120841", "", ""),
        "20261011_C0013",
        "20261011_120841_C0013",
    );
}

#[test]
fn names_from_older_tools_are_cleaned_up() {
    let canon = fields("20190324_074028", "Canon", "Canon_EOS_6D_Mark_II");
    let expected = "20190324_074028_Canon_Canon_EOS_6D_Mark_II_0378";
    check(
        &canon,
        "20190324_074028_Canon_Canon EOS 6D Mark II_0378",
        expected,
    );
    // UTC 로 잘못 붙은 날짜 (한국 시간으로는 다음 날)
    let video = fields("20261012_010841", "", "");
    check(&video, "20261011_160841_0013", "20261012_010841_0013");
}

#[test]
fn unrelated_date_in_name_is_kept() {
    let scan = fields("20231022_210440", "EPSON", "V600");
    check(
        &scan,
        "19990101_family",
        "20231022_210440_EPSON_V600_19990101_family",
    );
}

#[test]
fn date_in_the_middle_of_phone_names_is_not_repeated() {
    let phone = fields("20170901_183738", "samsung", "SM-G925K");
    check(
        &phone,
        "IMG_20170901_183738",
        "20170901_183738_samsung_SM-G925K",
    );
}

/// 형식을 바꿔 다시 실행해도 원본에서 바로 바꾼 것과 같아야 한다.
#[test]
fn switching_formats_gives_the_same_name_as_starting_fresh() {
    let cameras = [
        fields("20231022_210440", "SONY", "ILCE-7RM4"),
        fields("20231022_210440", "Canon", "Canon_EOS_R5"),
        fields("20231022_210440", "", ""),
        fields("", "SONY", "X100"),
    ];
    let stems = [
        "IMG1142-HDR",
        "DSC_0001",
        "onlyLetters",
        "20231022_C0013",
        "083A1365",
        "19990101_family",
    ];
    for camera in &cameras {
        for stem in stems {
            for (old, new) in FORMATS.iter().flat_map(|a| FORMATS.map(|b| (*a, b))) {
                let renamed = build(old, camera, stem);
                assert_eq!(
                    build(new, camera, &renamed),
                    build(new, camera, stem),
                    "{stem}: {old} 다음 {new}"
                );
            }
        }
    }
}
