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
    pub fn is_palindrome(mut head: Option<Box<ListNode>>) -> bool {
        let mut len = 0;
        let mut cur = &head;
        while let Some(n) = cur { len += 1; cur = &n.next; }

        let mut cur = &mut head;
        for _ in 0..len / 2 {
            cur = &mut cur.as_mut().unwrap().next;
        }
        let slow = cur.take();

        let mut prev: Option<Box<ListNode>> = None;
        let mut cur = slow;
        while let Some(mut node) = cur {
            cur = node.next.take();
            node.next = prev;
            prev = Some(node);
        }
        let mut right = prev;
        let mut left = head;

        while let Some(r) = right && let Some(l) = left {
            if r.val != l.val {
                return false
            }
            right = r.next;
            left = l.next;
        }

        true
    }
}
