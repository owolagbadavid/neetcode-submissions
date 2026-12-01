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
    pub fn remove_elements(head: Option<Box<ListNode>>, val: i32) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(0));
        dummy.next = head;
        let mut dummy = Some(dummy);

        let mut cur = dummy.as_mut();

        while let Some(current) = cur && let Some(next) = current.next.as_mut() {
            if next.val == val {
                current.next = next.next.take();
                cur = Some(current);
            } else {
                cur = current.next.as_mut();
            }
        }

        dummy.unwrap().next
    }
}
