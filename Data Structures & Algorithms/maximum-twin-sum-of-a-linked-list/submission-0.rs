// Definition for singly-linked list.
// #[derive(PartialEq, Eq, Clone, Debug)]
// pub struct ListNode {
//   pub val: i32,
//   pub next: Option<Box<ListNode>>
// }
// 
// impl ListNode {
//   #[inline]
//   fn new(val: i32) -> Self {
//     ListNode {
//       next: None,
//       val
//     }
//   }
// }
impl Solution {
    pub fn pair_sum(mut head: Option<Box<ListNode>>) -> i32 {
        let mut len = 0;
        let mut cur = head.as_ref();

        while cur.is_some() {
            cur = cur.unwrap().next.as_ref();
            len += 1;
        }

        let mut cur = head.as_mut().unwrap();
        for _ in 0..(len/2) - 1 {
            cur = cur.next.as_mut().unwrap();
        }

        let mut prev = None;
        let mut cur = cur.next.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
            node.next = prev;
            prev = Some(node);
        }

        let mut tail = prev;
        let mut max = 0;

        while let Some(mut h) = head && let Some(mut t) = tail {
            max = max.max(h.val + t.val);
            head = h.next.take();
            tail = t.next.take();
        }

        max
    }
}