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
    pub fn swap_nodes(mut head: Option<Box<ListNode>>, k: i32) -> Option<Box<ListNode>> {
        let mut swap = 0;
        let (mut len, mut sofar) = (0, 0);
        let mut current = head.as_mut();

        while let Some(node) = current {
            sofar += 1;
            if sofar == k {
                swap = node.val;
            }
            len += 1;
            current = node.next.as_mut();
        }

        sofar = 0; 
        current = head.as_mut();

        while let Some(node) = current {
            sofar += 1;
            if sofar == len - k + 1 {
                (swap, node.val) = (node.val, swap);
                break;
            }
            current = node.next.as_mut();
        }

        sofar = 0; 
        current = head.as_mut();

        while let Some(node) = current {
            sofar += 1;
            if sofar == k {
                (swap, node.val) = (node.val, swap);
                break;
            }
            current = node.next.as_mut();
        }


        head
    }
}
