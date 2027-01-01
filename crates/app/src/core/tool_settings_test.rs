use serde::Deserialize;

use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Sample {
    size: u32,
    is_open: bool,
}

// ADR 0014 : une section lue n'est pas un changement, et un changement n'est rendu qu'une fois.
#[test]
fn a_change_is_given_once() {
    let mut settings = ToolSettings::<Sample>::default();
    assert_eq!(settings.changed(), None);
    let section = toml::Value::try_from(Sample {
        size: 3,
        is_open: true,
    });
    assert_eq!(settings.load(&section.expect("a section")), Ok(()));
    assert_eq!((settings.size, settings.changed()), (3, None));

    settings.size = 4;
    let changed = settings.changed().expect("a change");
    assert_eq!(changed["size"].as_integer(), Some(4));
    assert_eq!(changed["is_open"].as_bool(), Some(true));
    assert_eq!(settings.changed(), None);
}

// RG-37 : une section illisible est refusée, et les réglages en cours restent.
#[test]
fn an_unreadable_section_changes_nothing() {
    let mut settings = ToolSettings::<Sample>::default();
    let section = toml::Value::try_from(Sample {
        size: 5,
        is_open: true,
    });
    assert_eq!(settings.load(&section.expect("a section")), Ok(()));
    let wrong = toml::Value::Table(toml::from_str("size = \"grand\"").expect("valid TOML"));
    assert_eq!(settings.load(&wrong), Err(InvalidSettings));
    assert_eq!(settings.size, 5);
}
