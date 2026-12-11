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

        loop {
            let mut sum = 0;
            let mut the_node = None;
            if l1.is_some() {
                the_node = l1;
                sum += the_node.as_mut().unwrap().val;
                l1 = the_node.as_mut().unwrap().next.take();
            }

            if l2.is_some() {
                the_node = l2;
                sum += the_node.as_mut().unwrap().val;
                l2 = the_node.as_mut().unwrap().next.take();
            }

            if carry > 0 {
                sum += carry;
                the_node = if the_node.is_none() { Some(Box::new(ListNode::new(0))) } else { the_node };
            }
           
            if the_node.is_none() {
                break;
            } else {
                (carry, sum) = (sum / 10, sum % 10);
                the_node.as_mut().unwrap().val = sum;
                tail.next = the_node;
                tail = tail.next.as_mut().unwrap();
            }
        }

        reverse(dummy.next.take())
    }
}
