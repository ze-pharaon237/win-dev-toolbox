use super::*;
use crate::tools::trivy::domain::settings::GIGABYTE;

const PRESERVED: u64 = 5 * GIGABYTE;

// RG-291 : juste au-dessus et juste en dessous de la limite.
#[test]
fn the_limit_is_exact() {
    let needed = PRESERVED + 100;
    assert_eq!(check(Some(needed), 100, PRESERVED), Ok(()));
    let free = needed - 1;
    let shortage = Shortage { free, needed };
    assert_eq!(check(Some(free), 100, PRESERVED), Err(shortage));
    assert_eq!(check(None, 100, PRESERVED), Ok(()));
}

// RG-291 : pour un premier `.jar`, 5,4 Go environ au plus haut, puisque la base de vulnérabilités est
// déjà installée quand vient la base Java.
#[test]
fn downloads_are_counted_one_after_the_other() {
    let vulnerabilities = Base::Vulnerabilities.sizes();
    let java = Base::Java.sizes();
    let both = [(Base::Vulnerabilities, 0), (Base::Java, 0)];
    assert_eq!(
        operation_size(&both, 0),
        vulnerabilities.installed + java.peak
    );
    assert_eq!(operation_size(&both[..1], 0), vulnerabilities.peak);
    assert_eq!(operation_size(&[], files_size(10, false)), 20);
    // RG-266 : la copie est déjà là.
    assert_eq!(operation_size(&[], files_size(10, true)), 10);
}

// L'ancienne base laisse sa place à la nouvelle.
#[test]
fn an_update_needs_less_space() {
    let Sizes {
        installed, peak, ..
    } = Base::Java.sizes();
    assert_eq!(
        operation_size(&[(Base::Java, installed)], 0),
        peak - installed
    );
    assert_eq!(operation_size(&[(Base::Java, 2 * peak)], 0), 0);
}

use crate::tools::trivy::domain::bases::Sizes;
