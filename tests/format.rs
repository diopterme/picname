use picname::format::Format;
use picname::metadata::Fields;

#[test]
fn valid_formats_are_shown_as_written() {
    for text in ["{date}_{number}", "{number}-{date} {model}_{make}"] {
        assert_eq!(text.parse::<Format>().unwrap().to_string(), text);
    }
    assert_eq!(
        Format::default().to_string(),
        "{date}_{make}_{model}_{number}"
    );
}

#[test]
fn empty_value_is_dropped_with_its_separator() {
    let format: Format = "{make} {date}-{model}_{number}".parse().unwrap();
    assert_eq!(format.render(&Fields::default(), "7"), "UnknownDate_7");
    assert_eq!(format.render(&Fields::default(), ""), "UnknownDate");
}

#[test]
fn invalid_formats_are_rejected() {
    for text in [
        "",
        "{date}",
        "{model}_{number}",
        "{date}_{date}_{number}",
        "{date}_{lens}_{number}",
        "{date}{number}",
        "{date}__{number}",
        "{date}_{number}_",
        "{date}/{number}",
        "trip_{date}_{number}",
        "{date}_{number",
    ] {
        assert!(text.parse::<Format>().is_err(), "{text}");
    }
}
