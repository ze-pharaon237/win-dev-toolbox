use super::*;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Sample {
    height: BlockHeight,
}

fn read(written: &str) -> Option<usize> {
    let sample: Result<Sample, _> = toml::from_str(&format!("height = \"{written}\""));
    sample.ok().map(|sample| sample.height.lines())
}

// RG-747 : chaque nombre permis est relu, et garde la forme d'avant.
#[test]
fn every_number_of_lines_is_read_back() {
    for lines in BlockHeight::LIMITS {
        let height = BlockHeight::new(lines);
        let written = toml::to_string(&Sample { height }).expect("a TOML");
        assert_eq!(written, format!("height = \"{lines}_lines\"\n"));
        assert_eq!(read(&format!("{lines}_lines")), Some(height.lines()));
    }
}

// RG-747 : un nombre hors limites prend la plus proche, et un autre texte est refusé.
#[test]
fn a_wrong_number_of_lines_is_handled() {
    let expected = [
        ("0_lines", 3),
        ("2_lines", 3),
        ("500_lines", 100),
        ("all", 100),
    ];
    for (written, lines) in expected {
        assert_eq!(read(written), Some(lines), "{written}");
    }
    for written in ["", "20", "lines", "-5_lines", "2.5_lines", "many_lines"] {
        assert_eq!(read(written), None, "{written}");
    }
}

// RG-671 : une note ne garde que les choix de son menu.
#[test]
fn a_note_has_the_heights_of_its_menu() {
    let found = ["3", "20", "100"].map(BlockHeight::find);
    assert!(found.iter().all(Option::is_some));
    assert_eq!(["4", "12", "all"].map(BlockHeight::find), [None; 3]);
}
