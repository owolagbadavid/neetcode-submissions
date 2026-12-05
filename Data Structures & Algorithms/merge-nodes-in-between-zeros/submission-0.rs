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
    pub fn merge_nodes(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(0));
        let mut current = &mut dummy;

        let mut sum = 0;

        let mut cur = head.as_ref().unwrap();

        while cur.next.is_some() {
            sum += cur.val;
            cur = cur.next.as_ref().unwrap();
            if cur.val == 0 {
                current.next = Some(Box::new(ListNode::new(sum)));
                current = current.next.as_mut().unwrap();
                sum = 0;
            }
        }

        dummy.next
    }
}
