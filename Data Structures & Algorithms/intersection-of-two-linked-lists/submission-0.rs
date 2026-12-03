// Definition for singly-linked list.
// #[derive(PartialEq, Eq, Clone, Debug)]
// pub struct ListNode {
//     pub val: i32,
//     pub next: Option<Rc<RefCell<ListNode>>>,
// }
//
// impl ListNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         ListNode { next: None, val }
//     }
// }

use std::rc::Rc;
use std::cell::RefCell;

impl Solution {
    pub fn get_intersection_node(
        head_a: Option<Rc<RefCell<ListNode>>>,
        head_b: Option<Rc<RefCell<ListNode>>>,
    ) -> Option<Rc<RefCell<ListNode>>> {
        let len = |mut head: Rc<RefCell<ListNode>>| {
            let mut len: i32 = 0;
            while head.borrow().next.as_ref().is_some() {
                let stuff = head.borrow().next.as_ref().unwrap().clone();
                head = stuff;
                len += 1;
            }

            (len, head)
        };
        let (f_len, f_tail) = len(head_a.as_ref().unwrap().clone());
        let (s_len, s_tail) = len(head_b.as_ref().unwrap().clone());

        if !Rc::ptr_eq(&f_tail, &s_tail) {
            None
        } else {
            let mut first = head_a.as_ref().unwrap().clone();
            let mut second = head_b.as_ref().unwrap().clone();

            let mut diff = (f_len - s_len).abs();
            if f_len > s_len {
                (first, second) = (second, first);
            }

            while diff > 0 {
                let stuff = second.borrow().next.as_ref().unwrap().clone();
                second = stuff;
                diff -= 1;
            }

            loop {
                if Rc::ptr_eq(&first, &second) {
                    break;
                }

                let stuff = second.borrow().next.as_ref().unwrap().clone();
                second = stuff;

                let stuff = first.borrow().next.as_ref().unwrap().clone();
                first = stuff;
            }
            
            Some(first)
        }
    }
}
