use std::fs;

use picname::config::{load_format, save_format};
use picname::format::Format;

#[test]
fn missing_file_gives_default_and_saved_format_is_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("picname").join("config.toml");
    assert_eq!(load_format(&path).unwrap(), Format::default());
    let format: Format = "{date}_{model}_{number}".parse().unwrap();
    save_format(&path, &format).unwrap();
    assert_eq!(load_format(&path).unwrap(), format);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "format = \"{date}_{model}_{number}\"\n"
    );
}

#[test]
fn mistakes_in_the_file_are_errors_that_name_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    for text in [
        "format = ",
        "fromat = \"{date}_{number}\"",
        "format = \"{date}\"",
    ] {
        fs::write(&path, text).unwrap();
        let error = format!("{:#}", load_format(&path).unwrap_err());
        assert!(error.contains("config.toml"), "{error}");
    }
}
