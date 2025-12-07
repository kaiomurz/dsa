/// Exposes API described [here](https://www.geeksforgeeks.org/dsa/singly-linked-list-tutorial/)
#[derive(Debug, Clone)]
struct SinglyLinkedNode<T> {
    data: T,
    next: Option<Box<SinglyLinkedNode<T>>>,
}

#[derive(Debug)]
pub struct SinglyLinkedList<T> {
    head: SinglyLinkedNode<T>,
}

impl<T1> SinglyLinkedList<T1> {
    pub fn new(data: T1) -> SinglyLinkedList<T1> {
        let head = SinglyLinkedNode {
            data: data,
            next: None,
        };
        SinglyLinkedList { head }
    }

    pub fn insert(&mut self, pos: usize, data: T1) {
        match pos {
            0 => self.insert_at_head(data),
            _ => self.insert_at_position(pos, data),
        }
    }

    pub fn insert_at_head(&mut self, data: T1) {
        let old_head = std::mem::replace(
            &mut self.head,
            SinglyLinkedNode {
                data: data,
                next: None,
            },
        );
        self.head.next = Some(Box::new(old_head));
    }

    pub fn get_nth(&self, pos: usize) -> &T1 {
        self.get_nth_node_ref(pos).unwrap()
    }

    fn insert_at_position(&mut self, pos: usize, data: T1) {
        // Find the node just before the insertion point
        let prev_node = self.get_nth_node(pos - 1).expect("Position out of bounds");
        let next = prev_node.next.take();
        let new_node = SinglyLinkedNode { data, next };
        prev_node.next = Some(Box::new(new_node));
    }

    fn get_nth_node(&mut self, n: usize) -> Result<&mut SinglyLinkedNode<T1>, String> {
        let mut node = &mut self.head;
        let mut count: usize = 0;
        while count < n {
            match &mut node.next {
                Some(singly_linked_node) => {
                    node = singly_linked_node;
                }
                None => return Err(format!("Position {n} out of bounds.")),
            }
            count += 1
        }
        Ok(node)
    }

    fn get_nth_node_ref(&self, n: usize) -> Result<&T1, String> {
        let mut node = &self.head;
        let mut count: usize = 0;
        while count < n {
            match &node.next {
                Some(singly_linked_node) => {
                    node = singly_linked_node;
                }
                None => return Err(format!("Position {n} out of bounds.")),
            }
            count += 1
        }
        Ok(&node.data)
    }
}
//TODO
// equivalent of __repr__
// Traversal : Traversing singly linked list (iterate over the whole thing)
// Insertion : At the beginning, At the end and At a specific position
// Deletion : From beginning, From end and From a specific position
// Searching : Find whether a given key exists in the list
// Updating (Modification) : Modify contents of linked list.
// Reversal : Reverse the linked list and make the last node as new head.
//
// Core Node Operations
// set_next() / get_next() - Manage node connections
// get_data() / set_data() - Access and modify node values
// List Traversal & Search
// get_nth() - Retrieve value at position n
// set_nth
// contains() - Check if value exists
// traverse() / iter() - Iterate through all elements
// display() / to_vec() - Convert to viewable format
// Insertion Operations
// insert_at_head() - Add to beginning
// insert_at_tail() - Add to end
// insert_at_position() - Add at specific index
// push() - Convenience for insert at tail
// Deletion Operations
// delete_at_head() - Remove from beginning
// delete_at_tail() - Remove from end
// delete_at_position() - Remove at specific index
// delete_by_value() - Remove first occurrence of value
// Modification
// update_at_position() - Change value at index
// reverse() - Reverse the list in place (or return new reversed list)
// Utility
// len() - Number of elements
// is_empty() - Check if list is empty
// clear() - Remove all elements
// Advanced (Optional)
// merge() - Combine two sorted lists
// find_middle() - Get middle element
// has_cycle() - Detect circular references
