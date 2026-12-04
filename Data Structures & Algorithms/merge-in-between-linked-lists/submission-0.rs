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
    pub fn merge_in_between(mut list1: Option<Box<ListNode>>, a: i32, b: i32, mut list2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut index = 0;
        let mut cur = list1.as_mut();
        let mut cont = None;
        while index <= b {
            if index == b {
                cont = cur.unwrap().next.take();
                break;
            }
            cur = cur.unwrap().next.as_mut();
            index += 1;
        }

        let mut index = 0;
        let mut cur = list1.as_mut().unwrap();

        while index < a - 1 {
            cur = cur.next.as_mut().unwrap();
            index += 1;
        }

        let l_tail = cur;
        l_tail.next = list2;

        let mut cur = l_tail.next.as_mut().unwrap();

        while cur.next.is_some() {
            cur = cur.next.as_mut().unwrap()
        }
        cur.next = cont;

        list1
    }
}
