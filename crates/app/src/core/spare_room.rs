//! La place qu'une liste garde pour grandir (RG-634). Rust ne la rend jamais de lui-même : une liste vidée
//! occupe toujours autant de mémoire.

#[cfg(test)]
#[path = "spare_room_test.rs"]
mod spare_room_test;

/// Rend ce qui ne sert plus, avec de la marge : sinon, chaque ligne supprimée recopierait la liste.
pub fn give_back<T>(list: &mut Vec<T>) {
    if list.capacity() / 4 > list.len() {
        list.shrink_to(2 * list.len());
    }
}
