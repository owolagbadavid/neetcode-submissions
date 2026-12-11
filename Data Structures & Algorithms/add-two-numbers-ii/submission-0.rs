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
    pub fn add_two_numbers(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let reverse = |l: Option<Box<ListNode>>| {
            let mut prev = None;
            let mut cur = l;
            while let Some(mut node) = cur {
                cur = node.next.take();
                node.next = prev;
                prev = Some(node);
            }

            prev
        };

        let (mut l1, mut l2, mut carry) = (reverse(l1), reverse(l2), 0);

        let mut dummy = Box::new(ListNode::new(0));
        let mut tail = &mut dummy;

        while l1.is_some() || l2.is_some() || carry > 0 {
            let mut sum = carry;
            if let Some(mut node) = l1 {
                sum += node.val;
                l1 = node.next.take();
            }
            if let Some(mut node) = l2 {
                sum += node.val;
                l2 = node.next.take();
            }

            (carry, sum) = (sum / 10, sum % 10);
            tail.next = Some(Box::new(ListNode::new(sum)));
            tail = tail.next.as_mut().unwrap();
        }

        reverse(dummy.next.take())
    }
}
