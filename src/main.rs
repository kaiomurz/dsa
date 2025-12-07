use pyrads::ds::singly_linked_list::SinglyLinkedList;

fn main() {
    let mut sll = SinglyLinkedList::new(5);
    println!("{sll:?}");
    sll.insert_at_head(7);
    println!("{sll:?}");
    sll.insert(0, 9);
    println!("{sll:?}");
    let second = sll.get_nth(1);
    println!("{second}");
    println!("{sll:?}");
    sll.insert(1, 6174);
    println!("{sll:?}");
}
