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
    pub fn remove_nodes(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut prev = None;
        let mut curr = head;

        while let Some(mut node) = curr {
            curr = node.next.take();
            node.next = prev;
            prev = Some(node);
        }

        let mut max = 0;
        let mut dummy = Box::new(ListNode::new(0));
        let mut tail = &mut dummy;
        let mut cur = prev;

        while let Some(mut node) = cur {
            cur = node.next.take();
            max = max.max(node.val);
            if node.val >= max {
                tail.next = Some(node);
                tail = tail.next.as_mut().unwrap();
            }
        }

        let mut prev = None;
        let mut curr = dummy.next;

        while let Some(mut node) = curr {
            curr = node.next.take();
            node.next = prev;
            prev = Some(node);
        }

        prev
    }
}
