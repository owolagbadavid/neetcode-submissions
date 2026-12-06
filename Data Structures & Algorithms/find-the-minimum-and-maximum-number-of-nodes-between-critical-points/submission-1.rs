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
    pub fn nodes_between_critical_points(head: Option<Box<ListNode>>) -> Vec<i32> {
        let mut previous = head.as_ref().unwrap().val;
        let (mut first, mut last) = (-1, -1);

        let head = head.unwrap().next;
        let mut cur = head.as_ref().unwrap();
        let mut index = 1;
        let mut min = i32::MAX;

        while let Some(next) = cur.next.as_ref() {
            if (previous > cur.val && next.val > cur.val) || (previous < cur.val && next.val < cur.val) {
                if last != -1 {
                    min = min.min(index - last);
                }
                if first == - 1 { 
                    first = index;
                }
                last = index;
            }
            index += 1;
            previous = cur.val;
            cur = next;
        }

        if first == last { vec![-1, -1] } else { vec![min, last - first] }
    }
}
