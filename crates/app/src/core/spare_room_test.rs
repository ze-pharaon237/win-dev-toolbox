use super::*;

// RG-634 : une liste vidée rend sa place, une liste un peu raccourcie n'est pas recopiée.
#[test]
fn only_a_much_shorter_list_gives_its_room_back() {
    let mut list = vec![0; 1000];
    list.truncate(300);
    give_back(&mut list);
    assert_eq!(list.capacity(), 1000);
    list.truncate(10);
    give_back(&mut list);
    assert!(list.capacity() < 100);
    assert_eq!(list, vec![0; 10]);
}
