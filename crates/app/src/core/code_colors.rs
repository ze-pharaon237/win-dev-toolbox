//! La coloration d'un bloc de code (RG-342, RG-343, RG-378, RG-379, RG-436, RG-437). Sans egui (RG-19).
//! La bibliothèque `syntect` lit une ligne à la fois, avec les grammaires de Sublime Text. Un code
//! incorrect est au pire mal coloré, jamais modifié.

use std::{
    cell::RefCell,
    collections::VecDeque,
    rc::{Rc, Weak},
    sync::LazyLock,
};

use serde::{Deserialize, Serialize};
use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxReference, SyntaxSet};

#[cfg(test)]
#[path = "code_colors_test.rs"]
mod code_colors_test;

/// RG-437 : colorer une ligne prend un temps proportionnel à sa longueur, à chaque frappe.
pub const LONGEST_COLORED: usize = 16 * 1024;

/// Ceux du menu (RG-436). Ces noms sont ceux de `settings.toml` : ils ne changent plus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CodeLanguage {
    /// Un texte brut.
    #[default]
    Plain,
    Batch,
    C,
    Cpp,
    CSharp,
    Css,
    Diff,
    Go,
    Groovy,
    Html,
    Java,
    JavaScript,
    Json,
    Makefile,
    Markdown,
    Php,
    Properties,
    Python,
    Ruby,
    Rust,
    Shell,
    Sql,
    TypeScript,
    Xml,
    Yaml,
}

impl CodeLanguage {
    /// Dans l'ordre du menu.
    pub const ALL: [Self; 25] = [
        Self::Plain,
        Self::Batch,
        Self::C,
        Self::Cpp,
        Self::CSharp,
        Self::Css,
        Self::Diff,
        Self::Go,
        Self::Groovy,
        Self::Html,
        Self::Java,
        Self::JavaScript,
        Self::Json,
        Self::Makefile,
        Self::Markdown,
        Self::Php,
        Self::Properties,
        Self::Python,
        Self::Ruby,
        Self::Rust,
        Self::Shell,
        Self::Sql,
        Self::TypeScript,
        Self::Xml,
        Self::Yaml,
    ];

    /// Son nom dans le fichier d'une note, celui du Markdown courant.
    pub fn written(self) -> Option<&'static str> {
        Some(match self {
            Self::Plain => return None,
            Self::Batch => "batch",
            Self::C => "c",
            Self::Cpp => "cpp",
            Self::CSharp => "csharp",
            Self::Css => "css",
            Self::Diff => "diff",
            Self::Go => "go",
            Self::Groovy => "groovy",
            Self::Html => "html",
            Self::Java => "java",
            Self::JavaScript => "javascript",
            Self::Json => "json",
            Self::Makefile => "makefile",
            Self::Markdown => "markdown",
            Self::Php => "php",
            Self::Properties => "properties",
            Self::Python => "python",
            Self::Ruby => "ruby",
            Self::Rust => "rust",
            Self::Shell => "shell",
            Self::Sql => "sql",
            Self::TypeScript => "typescript",
            Self::Xml => "xml",
            Self::Yaml => "yaml",
        })
    }

    /// Rien pour un langage absent du menu, qui est gardé tel quel (RG-378).
    pub fn find(written: Option<&str>) -> Option<Self> {
        let Some(written) = written else {
            return Some(Self::Plain);
        };
        // D'autres sites ajoutent un titre ou des numéros de ligne après le langage.
        let name = written.split([' ', ',', '{']).next().unwrap_or_default();
        let written = name.to_ascii_lowercase();
        let known = Self::ALL.into_iter();
        let mut known = known.filter(|language| language.written() == Some(&*written));
        known.next().or_else(|| {
            Some(match &*written {
                "text" | "txt" | "plaintext" => Self::Plain,
                "bat" | "cmd" => Self::Batch,
                "c++" => Self::Cpp,
                "cs" | "c#" => Self::CSharp,
                "gradle" => Self::Groovy,
                "js" | "jsx" => Self::JavaScript,
                "make" => Self::Makefile,
                "md" => Self::Markdown,
                "py" => Self::Python,
                "rb" => Self::Ruby,
                "rs" => Self::Rust,
                "sh" | "bash" | "zsh" => Self::Shell,
                "ts" | "tsx" => Self::TypeScript,
                "yml" => Self::Yaml,
                _ => return None,
            })
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeToken {
    Plain,
    Keyword,
    Text,
    /// Une constante aussi.
    Number,
    Comment,
    /// Celle d'un JSON ou d'un YAML, une balise ou un attribut.
    Key,
    Function,
    /// Un type ou une classe.
    Type,
}

static LANGUAGES: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);

/// Ce que `syntect` appelle une portée, et sa couleur. La première qui convient l'emporte.
static TOKENS: LazyLock<Vec<(Scope, CodeToken)>> = LazyLock::new(|| {
    let tokens = [
        ("comment", CodeToken::Comment),
        ("constant.character.escape", CodeToken::Number),
        ("meta.mapping.key", CodeToken::Key),
        ("string", CodeToken::Text),
        ("constant", CodeToken::Number),
        ("keyword.operator", CodeToken::Plain),
        ("storage.type.function.arrow", CodeToken::Plain),
        // Le « L » de `600L`.
        ("storage.type.numeric", CodeToken::Number),
        ("keyword", CodeToken::Keyword),
        ("storage", CodeToken::Keyword),
        ("variable.language", CodeToken::Keyword),
        ("variable.function", CodeToken::Function),
        ("variable.annotation", CodeToken::Type),
        ("entity.name.function", CodeToken::Function),
        ("support.function", CodeToken::Function),
        ("entity.name.tag", CodeToken::Key),
        ("entity.other.attribute-name", CodeToken::Key),
        ("entity.name", CodeToken::Type),
        ("entity.other.inherited-class", CodeToken::Type),
        ("support.type.property-name", CodeToken::Key),
        ("support", CodeToken::Type),
        ("markup.inserted", CodeToken::Text),
        ("markup.deleted", CodeToken::Keyword),
        ("markup.heading", CodeToken::Key),
        // Une valeur au milieu d'un texte, comme `${nom}`.
        ("meta.interpolation", CodeToken::Plain),
        ("meta.template.expression", CodeToken::Plain),
    ];
    let known = tokens.into_iter();
    known
        .filter_map(|(name, token)| Some((Scope::new(name).ok()?, token)))
        .collect()
});

static JSON_PARTS: LazyLock<[Scope; 2]> = LazyLock::new(|| {
    let names = [
        "meta.structure.dictionary",
        "meta.structure.dictionary.value",
    ];
    names.map(|name| Scope::new(name).unwrap_or_default())
});

/// Ce que `syntect` retient d'une ligne à la suivante.
#[derive(Clone, PartialEq)]
struct State {
    parse: ParseState,
    scopes: ScopeStack,
}

impl State {
    fn token(&self) -> CodeToken {
        let scopes = self.scopes.as_slice().iter().rev();
        let mut found = scopes.filter_map(|scope| {
            let mut tokens = TOKENS.iter();
            tokens.find(|(wanted, _)| wanted.is_prefix_of(*scope))
        });
        let token = found.next().map_or(CodeToken::Plain, |(_, token)| *token);
        if token == CodeToken::Text && self.is_in_json_key() {
            return CodeToken::Key;
        }
        token
    }

    /// La clé d'un JSON n'a pas de portée à elle : c'est un texte de l'objet qui n'est pas dans une valeur.
    fn is_in_json_key(&self) -> bool {
        let [object, value] = &*JSON_PARTS;
        let mut scopes = self.scopes.as_slice().iter().rev();
        let nearest = scopes.find(|scope| object.is_prefix_of(**scope));
        nearest.is_some_and(|scope| !value.is_prefix_of(*scope))
    }
}

/// Ce qui n'est pas fini au bout d'une ligne, et continue sur la suivante. Vide au début d'un bloc. Les
/// lignes voisines partagent presque toujours le même.
#[derive(Clone, Default)]
pub struct Carried(Option<Rc<State>>);

impl PartialEq for Carried {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(mine), Some(other)) => Rc::ptr_eq(mine, other) || mine == other,
            (None, None) => true,
            _ => false,
        }
    }
}

/// Un JSON passe sans cesse par les mêmes états : au-delà, les moins récents sont oubliés.
const REMEMBERED: usize = 32;

thread_local! {
    /// Les derniers états rencontrés. `Weak` ne les retient pas : ils partent avec le dernier texte.
    static RECENT: RefCell<VecDeque<Weak<State>>> = const { RefCell::new(VecDeque::new()) };
}

/// RG-634 : l'exemplaire déjà en mémoire, s'il y en a un. Chaque ligne en garderait sinon une copie, bien
/// plus lourde que son texte.
fn shared(state: State) -> Rc<State> {
    RECENT.with_borrow_mut(|recent| {
        let known = recent.iter().enumerate().find_map(|(index, known)| {
            let known = known.upgrade().filter(|known| **known == state)?;
            Some((index, known))
        });
        let (index, state) = known.map_or_else(
            || (None, Rc::new(state)),
            |(index, state)| (Some(index), state),
        );
        if let Some(index) = index {
            recent.remove(index);
        }
        recent.push_front(Rc::downgrade(&state));
        recent.truncate(REMEMBERED);
        state
    })
}

/// Rien pour un texte brut, ou un langage que `syntect` ne connaît pas. Un langage absent du menu peut
/// donc avoir des couleurs.
fn grammar(written: &str) -> Option<&'static SyntaxReference> {
    let name = match CodeLanguage::find(Some(written)) {
        Some(CodeLanguage::Plain) => return None,
        // `syntect` n'a pas TypeScript : le JavaScript en est très proche.
        Some(CodeLanguage::TypeScript) => "js",
        Some(CodeLanguage::Batch) => "bat",
        Some(CodeLanguage::CSharp) => "cs",
        Some(CodeLanguage::Shell) => "sh",
        Some(language) => language.written().unwrap_or_default(),
        None => written.split_whitespace().next()?,
    };
    LANGUAGES.find_syntax_by_token(name)
}

/// Donne chaque morceau de la ligne à `add`, dans l'ordre et sans trou : où il finit, et ce qu'il est.
/// `written` : le langage écrit dans la note. `carried` vient de la ligne du dessus. Rend ce qui continue
/// sur la suivante.
pub fn read_line(
    written: Option<&str>,
    line: &str,
    carried: &Carried,
    mut add: impl FnMut(usize, CodeToken),
) -> Carried {
    let grammar = written.and_then(grammar);
    let state = match (&carried.0, grammar) {
        _ if line.len() > LONGEST_COLORED => None,
        (_, None) => None,
        (Some(state), _) => Some(State::clone(state)),
        (None, Some(grammar)) => Some(State {
            parse: ParseState::new(grammar),
            scopes: ScopeStack::new(),
        }),
    };
    let Some(mut state) = state else {
        add(line.len(), CodeToken::Plain);
        return carried.clone();
    };
    // Ces grammaires attendent le retour à la ligne.
    let Ok(changes) = state.parse.parse_line(&format!("{line}\n"), &LANGUAGES) else {
        add(line.len(), CodeToken::Plain);
        return carried.clone();
    };
    let mut at = 0;
    for (place, change) in changes {
        let place = place.min(line.len());
        if place > at {
            add(place, state.token());
            at = place;
        }
        // Une grammaire fautive ne ferait que mal colorer.
        let _ = state.scopes.apply(&change);
    }
    if at < line.len() {
        add(line.len(), state.token());
    }
    match &carried.0 {
        Some(before) if **before == state => carried.clone(),
        _ => Carried(Some(shared(state))),
    }
}
