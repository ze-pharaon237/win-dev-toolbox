//! RG-291 : un scan ou un téléchargement laisse toujours assez de place libre sur le disque.

use super::bases::Base;

#[cfg(test)]
#[path = "disk_space_test.rs"]
mod disk_space_test;

/// Trivy peut extraire le contenu d'un `.jar` à côté de sa copie.
const COPIES: u64 = 2;

/// RG-292 : la place qui manque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortage {
    pub free: u64,
    /// Opération et place à préserver comprises.
    pub needed: u64,
}

/// La place prise au plus haut par les téléchargements, l'un après l'autre, puis par le scan.
/// `downloads` : chaque base, avec la place qu'elle occupe déjà. Trivy supprime l'ancienne avant
/// d'installer la nouvelle.
pub fn operation_size(downloads: &[(Base, u64)], copy: u64) -> u64 {
    let mut kept = 0;
    let mut highest = 0;
    for (base, current) in downloads {
        let sizes = base.sizes();
        highest = highest.max(kept + sizes.peak.saturating_sub(*current));
        kept += sizes.installed.saturating_sub(*current);
    }
    highest.max(kept) + COPIES * copy
}

/// `free` est vide si Windows ne donne pas la place libre : rien ne peut alors être comparé.
pub fn check(free: Option<u64>, operation: u64, preserved: u64) -> Result<(), Shortage> {
    let needed = operation + preserved;
    match free {
        Some(free) if free < needed => Err(Shortage { free, needed }),
        _ => Ok(()),
    }
}
