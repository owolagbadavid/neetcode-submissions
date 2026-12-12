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
    pub fn swap_pairs(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(0));
        dummy.next = head;

        let mut h = &mut dummy;

        while h.next.is_some() && h.next.as_ref().unwrap().next.is_some() {
            let mut prev = h.next.take().unwrap();
            let mut cur = prev.next.take().unwrap();
            prev.next = cur.next.take();
            cur.next = Some(prev);
            h.next = Some(cur);
            h = h.next.as_mut().unwrap().next.as_mut().unwrap();
        }

        dummy.next
    }
}
