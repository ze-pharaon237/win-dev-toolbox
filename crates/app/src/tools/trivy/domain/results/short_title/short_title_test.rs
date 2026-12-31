use super::of;

// RG-554 : un, plusieurs et aucun nom répété.
#[test]
fn repeated_names_are_removed() {
    for (library, title, expected) in [
        (
            "lodash",
            "lodash: Prototype pollution",
            "Prototype pollution",
        ),
        ("vite", "vite: vite-plus: Vite: Remote code", "Remote code"),
        (
            "org.apache:log4j-core",
            "log4j-core: Remote code",
            "Remote code",
        ),
        (
            "@babel/traverse",
            "traverse: Code execution",
            "Code execution",
        ),
        ("vite", "Remote code: a story", "Remote code: a story"),
        // Un autre nom reste, une seule fois.
        (
            "vite",
            "launch-editor: launch-editor: Injection",
            "launch-editor: Injection",
        ),
        ("vite", "vite: XSS: in templates", "XSS: in templates"),
    ] {
        assert_eq!(of(title, library), expected, "{library}");
    }
}

// Jamais de titre vide, et un nom d'une lettre ne se retrouve pas partout.
#[test]
fn a_title_is_never_lost() {
    assert_eq!(of("vite: ", "vite"), "vite:");
    assert_eq!(of("vite", "vite"), "vite");
    assert_eq!(of("", "vite"), "");
    assert_eq!(of("java: Crash", "a"), "java: Crash");
    assert_eq!(of("a: Crash", "a"), "Crash");
}
