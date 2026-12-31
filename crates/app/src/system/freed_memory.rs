//! La mémoire que l'appli a libérée, mais que Windows garde pour la lui redonner plus vite (RG-635).

/// La rend au système. Sans effet sur ce que l'appli utilise encore.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Rust ne sait pas rendre la mémoire libérée : il faut appeler Windows"
)]
pub fn give_back() {
    use std::{mem::size_of_val, ptr};

    use windows_sys::Win32::System::{
        Memory::{HeapOptimizeResources, HeapSetInformation},
        SystemServices::{
            HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION, HEAP_OPTIMIZE_RESOURCES_INFORMATION,
        },
    };

    let wanted = HEAP_OPTIMIZE_RESOURCES_INFORMATION {
        Version: HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION,
        Flags: 0,
    };
    // SAFETY : un pointeur nul désigne toutes les réserves de mémoire de l'appli. `wanted` est du type
    // attendu, avec sa taille, et vit jusqu'au retour. En cas d'échec, rien ne change.
    unsafe {
        HeapSetInformation(
            ptr::null_mut(),
            HeapOptimizeResources,
            ptr::from_ref(&wanted).cast(),
            size_of_val(&wanted),
        );
    }
}

/// Linux ne sert qu'aux tests.
#[cfg(not(windows))]
pub fn give_back() {}
