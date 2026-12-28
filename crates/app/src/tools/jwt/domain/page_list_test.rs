use super::*;

fn list(count: u32) -> PageList {
    let mut list = PageList::default();
    for number in 1..=count {
        list.add(&Page::new(format!("Token {number}")), None);
    }
    list.current = 1;
    list
}

fn number(name: &str) -> Option<u32> {
    name.strip_prefix("Token ")?.parse().ok()
}

// RG-163 : une page épinglée rejoint la fin du groupe du haut, et en ressort juste dessous.
#[test]
fn pinned_pages_are_grouped_at_the_top() {
    let mut list = list(4);
    list.set_pinned(3, true);
    list.set_pinned(2, true);
    assert_eq!(list.ids(), [3, 2, 1, 4]);
    list.set_pinned(3, false);
    assert_eq!(list.ids(), [2, 3, 1, 4]);
    list.set_pinned(99, true);
    assert_eq!(list.ids(), [2, 3, 1, 4]);
}

// RG-116 : la copie est sous l'originale. Celle d'une page épinglée, sous le groupe.
#[test]
fn a_copy_is_next_to_its_original() {
    let mut list = list(3);
    assert_eq!(list.add(&Page::default(), Some(1)), 4);
    assert_eq!(list.ids(), [1, 4, 2, 3]);
    list.set_pinned(3, true);
    list.set_pinned(2, true);
    list.add(&Page::default(), Some(3));
    assert_eq!(list.ids(), [3, 2, 5, 1, 4]);
}

// La page affichée est remplacée par sa voisine, et un numéro ne resert jamais.
#[test]
fn removing_the_current_page_shows_its_neighbor() {
    let mut list = list(3);
    list.current = 2;
    list.remove(2);
    assert_eq!(list.current, 3);
    list.remove(3);
    assert_eq!(list.current, 1);
    assert_eq!(list.add(&Page::default(), None), 4);
    list.remove(1);
    list.remove(4);
    assert_eq!(list.current, 0);
    assert!(list.is_empty());
}

// RG-116 : le numéro suit le plus grand, même après une suppression ou un changement de nom.
#[test]
fn default_names_are_numbered() {
    assert_eq!(PageList::default().next_number(number), 1);
    let mut list = list(3);
    list.remove(1);
    assert_eq!(list.next_number(number), 4);
    list.get_mut(3).expect("page 3").name = "API".to_owned();
    assert_eq!(list.next_number(number), 3);
}
