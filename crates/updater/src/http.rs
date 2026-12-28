//! RG-45 : seules les adresses de GitHub sont contactées, en HTTPS, redirections comprises.

use update_protocol::Failure;

#[cfg(test)]
#[path = "http_test.rs"]
mod http_test;

/// La liste complète des serveurs. Le dernier est celui des fichiers publiés.
const ALLOWED_HOSTS: [&str; 3] = [
    "api.github.com",
    "github.com",
    "release-assets.githubusercontent.com",
];
/// Un téléchargement en demande une. La marge reste faible exprès.
const MAX_REDIRECTS: usize = 3;

/// Une adresse déjà contrôlée : impossible d'en créer une autre hors de ce fichier.
#[derive(Debug, PartialEq, Eq)]
pub struct Url {
    host: &'static str,
    path: String,
}

impl Url {
    pub fn parse(text: &str) -> Result<Self, Failure> {
        let rest = text.strip_prefix("https://").ok_or(Failure::Invalid)?;
        let (host, path) = rest.split_once('/').ok_or(Failure::Invalid)?;
        // L'égalité stricte refuse aussi un port ou un compte : « github.com@ailleurs.example ».
        let host = ALLOWED_HOSTS.into_iter().find(|allowed| *allowed == host);
        let host = host.ok_or(Failure::Invalid)?;
        if !path.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err(Failure::Invalid);
        }
        let path = format!("/{path}");
        Ok(Self { host, path })
    }

    pub fn host(&self) -> &str {
        self.host
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

/// Reçoit le contenu, morceau par morceau. Une erreur arrête la lecture.
pub type Sink<'a> = dyn FnMut(&[u8]) -> Result<(), Failure> + 'a;

pub enum Answer {
    /// Le contenu a été lu en entier.
    Done,
    Redirect(String),
    /// Tout autre code HTTP, par exemple 404.
    Status(u16),
}

/// Une demande de lecture, sans suivre les redirections. Remplacée dans les tests.
pub trait Transport {
    fn get(&self, url: &Url, sink: &mut Sink<'_>) -> Result<Answer, Failure>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Fetched {
    Done,
    NotFound,
}

/// Lit `url` jusqu'à `max_size` octets. Chaque redirection est contrôlée avant d'être suivie.
pub fn fetch(
    network: &dyn Transport,
    url: &str,
    max_size: usize,
    sink: &mut Sink<'_>,
) -> Result<Fetched, Failure> {
    let mut url = Url::parse(url)?;
    let mut left = max_size;
    let mut limited = |bytes: &[u8]| {
        left = left.checked_sub(bytes.len()).ok_or(Failure::Invalid)?;
        sink(bytes)
    };
    for _ in 0..=MAX_REDIRECTS {
        match network.get(&url, &mut limited)? {
            Answer::Done => return Ok(Fetched::Done),
            Answer::Redirect(next) => url = Url::parse(&next)?,
            Answer::Status(404) => return Ok(Fetched::NotFound),
            Answer::Status(_) => return Err(Failure::Refused),
        }
    }
    Err(Failure::Invalid)
}
