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
        let mut last = head.as_ref().unwrap().val;
        let mut res = vec![];

        let head = head.unwrap().next;
        let mut cur = head.as_ref().unwrap();
        let mut index = 1;
        let mut min = i32::MAX;
        let mut max = i32::MAX;

        while let Some(next) = cur.next.as_ref() {
            if (last > cur.val && next.val > cur.val) || (last < cur.val && next.val < cur.val) {
                res.push(index);
                let len = res.len();
                if len > 1 {
                    min = min.min(res[len-1] - res[len-2]);
                    max = index - res[0];
                }
            }
            index += 1;
            last = cur.val;
            cur = next;
        }

        if res.len() < 2 {
            vec![-1, -1]
        } else {
            vec![min, max]
        }
    }
}
