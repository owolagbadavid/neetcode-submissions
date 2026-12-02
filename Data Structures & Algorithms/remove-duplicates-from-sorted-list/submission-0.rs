// Definition for singly-linked list.
// #[derive(PartialEq, Eq, Clone, Debug)]
// pub struct ListNode {
//     pub val: i32,
//     pub next: Option<Box<ListNode>>,
// }
//
// impl ListNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         ListNode { next: None, val }
//     }
// }

impl Solution {
    pub fn delete_duplicates(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut cur = head.as_mut();

        while cur.is_some() {
            let node = cur.unwrap();
            if node.next.is_some() && node.next.as_ref().unwrap().val == node.val {
                node.next = node.next.take().unwrap().next;
                cur = Some(node);
            } else {
                cur = node.next.as_mut();
            }
        }

        head
    }
}
