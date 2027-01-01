use super::*;

const HTTP: &str = "cd3eb016-35fb-5094-929b-558a96fad6f3";
const DATES: &str = "ade2ca70-3891-5945-98fb-dc099432e06a";

// RG-649 : les deux formats de `Manifest.toml`.
#[test]
fn every_library_is_cited() {
    let old = format!("[[HTTP]]\nuuid = \"{HTTP}\"\n[[Dates]]\nuuid = \"{DATES}\"\n");
    let new = format!(
        "julia_version = \"1.9.0\"\n[[deps.HTTP]]\ndeps = [\"Dates\"]\nuuid = \"{HTTP}\"\n\
         [[deps.Dates]]\nuuid = \"{DATES}\"\n"
    );
    for manifest in [old, new] {
        let project: Table = citing_all(&manifest)
            .expect("a project")
            .parse()
            .expect("valid");
        let libraries = project["deps"].as_table().expect("libraries");
        let mut ids: Vec<_> = libraries.values().filter_map(Value::as_str).collect();
        ids.sort_unstable();
        assert_eq!(ids, [DATES, HTTP]);
    }
    assert_eq!(citing_all("[[abîmé"), None);
}
