//! RG-45 : la connexion elle-même, par WinHTTP. Windows contrôle le certificat du serveur et
//! applique le proxy du PC. Seul fichier du projet qui se connecte.
#![expect(
    unsafe_code,
    reason = "WinHTTP est une bibliothèque C de Windows : il faut l'appeler directement (ADR 0013)"
)]

use std::{ffi::c_void, ptr};

use update_protocol::Failure;
use windows_sys::Win32::Networking::WinHttp::{
    INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_DISABLE_COOKIES,
    WINHTTP_FLAG_SECURE, WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_OPTION_REDIRECT_POLICY,
    WINHTTP_OPTION_REDIRECT_POLICY_NEVER, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_LOCATION,
    WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetOption, WinHttpSetTimeouts,
};

use crate::http::{Answer, Sink, Transport, Url};

/// GitHub refuse une demande sans nom de programme. Celui-ci ne dit pas la version en place.
const PROGRAM_NAME: &str = "NgBlays-DevToolBox-updater";
/// En millisecondes. Un serveur bloqué ne doit pas faire attendre sans fin.
const CONNECT_TIMEOUT: i32 = 10_000;
const ANSWER_TIMEOUT: i32 = 30_000;
const CHUNK: usize = 64 * 1024;

pub struct WinHttp;

/// Un objet créé par WinHTTP, fermé automatiquement en fin de vie.
struct Handle(*mut c_void);

impl Handle {
    /// WinHTTP rend un pointeur nul en cas d'échec.
    fn new(handle: *mut c_void) -> Result<Self, Failure> {
        (!handle.is_null())
            .then_some(Self(handle))
            .ok_or(Failure::Network)
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY : l'objet est valide, et n'est fermé qu'ici, une seule fois.
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Windows attend de l'UTF-16 terminé par un zéro.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Les fonctions de WinHTTP rendent zéro en cas d'échec.
fn check(result: i32) -> Result<(), Failure> {
    (result != 0).then_some(()).ok_or(Failure::Network)
}

fn set_option(request: &Handle, option: u32, value: u32) -> Result<(), Failure> {
    // SAFETY : `value` est un nombre de 4 octets, lu pendant l'appel seulement.
    check(unsafe { WinHttpSetOption(request.0, option, (&raw const value).cast(), 4) })
}

impl Transport for WinHttp {
    fn get(&self, url: &Url, sink: &mut Sink<'_>) -> Result<Answer, Failure> {
        let (name, host) = (wide(PROGRAM_NAME), wide(url.host()));
        let (verb, path) = (wide("GET"), wide(url.path()));

        // L'ordre compte : les objets sont fermés dans l'ordre inverse de leur création.
        // SAFETY : les textes finissent par un zéro et vivent jusqu'à la fin de la fonction. Les
        // pointeurs nuls sont permis : ils demandent les valeurs par défaut.
        let session = Handle::new(unsafe {
            let proxy = WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY;
            WinHttpOpen(name.as_ptr(), proxy, ptr::null(), ptr::null(), 0)
        })?;
        let (connect, answer) = (CONNECT_TIMEOUT, ANSWER_TIMEOUT);
        // SAFETY : `session` est ouverte.
        check(unsafe { WinHttpSetTimeouts(session.0, connect, connect, answer, answer) })?;
        let port = INTERNET_DEFAULT_HTTPS_PORT;
        // SAFETY : comme pour `session`, qui reste ouverte plus longtemps que `server`.
        let server = Handle::new(unsafe { WinHttpConnect(session.0, host.as_ptr(), port, 0) })?;
        // SAFETY : de même avec `server`. WINHTTP_FLAG_SECURE impose HTTPS.
        let request = Handle::new(unsafe {
            WinHttpOpenRequest(
                server.0,
                verb.as_ptr(),
                path.as_ptr(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                WINHTTP_FLAG_SECURE,
            )
        })?;
        // Les redirections sont contrôlées puis suivies par `http::fetch`.
        let never = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        set_option(&request, WINHTTP_OPTION_REDIRECT_POLICY, never)?;
        set_option(
            &request,
            WINHTTP_OPTION_DISABLE_FEATURE,
            WINHTTP_DISABLE_COOKIES,
        )?;

        // SAFETY : `request` est ouverte, et la demande n'a ni en-tête ajouté ni contenu.
        check(unsafe { WinHttpSendRequest(request.0, ptr::null(), 0, ptr::null(), 0, 0, 0) })?;
        // SAFETY : `request` est ouverte, et le second paramètre doit être nul.
        check(unsafe { WinHttpReceiveResponse(request.0, ptr::null_mut()) })?;

        match status(&request)? {
            200 => read_body(&request, sink).map(|()| Answer::Done),
            301 | 302 | 303 | 307 | 308 => location(&request).map(Answer::Redirect),
            code => Ok(Answer::Status(code)),
        }
    }
}

fn status(request: &Handle) -> Result<u16, Failure> {
    let mut code = 0_u32;
    let mut size = 4_u32;
    // SAFETY : `code` fait bien `size` octets, et les deux vivent jusqu'au retour.
    check(unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            (&raw mut code).cast(),
            &raw mut size,
            ptr::null_mut(),
        )
    })?;
    u16::try_from(code).map_err(|_| Failure::Invalid)
}

/// L'adresse vers laquelle GitHub renvoie.
fn location(request: &Handle) -> Result<String, Failure> {
    // Largement assez : GitHub y met une adresse signée, d'environ 1000 caractères.
    let mut text = vec![0_u16; 8 * 1024];
    let mut size = u32::try_from(text.len() * 2).map_err(|_| Failure::Invalid)?;
    // SAFETY : `text` fait bien `size` octets. Trop petit, WinHTTP échoue sans rien dépasser.
    let result = unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_LOCATION,
            ptr::null(),
            text.as_mut_ptr().cast(),
            &raw mut size,
            ptr::null_mut(),
        )
    };
    check(result).map_err(|_| Failure::Invalid)?;
    // `size` est en octets, sans le zéro final.
    text.truncate(size as usize / 2);
    String::from_utf16(&text).map_err(|_| Failure::Invalid)
}

fn read_body(request: &Handle, sink: &mut Sink<'_>) -> Result<(), Failure> {
    let mut chunk = vec![0_u8; CHUNK];
    loop {
        let mut read = 0_u32;
        // SAFETY : `chunk` fait bien CHUNK octets, et `read` vit jusqu'au retour.
        check(unsafe {
            let size = CHUNK as u32;
            WinHttpReadData(request.0, chunk.as_mut_ptr().cast(), size, &raw mut read)
        })?;
        match chunk.get(..read as usize) {
            // Zéro octet : la fin du contenu.
            None | Some([]) => return Ok(()),
            Some(bytes) => sink(bytes)?,
        }
    }
}
