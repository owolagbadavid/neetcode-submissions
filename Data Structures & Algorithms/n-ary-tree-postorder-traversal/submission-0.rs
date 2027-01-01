// Definition for a N-ary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct Node {
//     pub val: i32,
//     pub children: Vec<Rc<RefCell<Node>>>,
// }
//
// impl Node {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         Node {
//             val,
//             children: Vec::new(),
//         }
//     }
// }

use std::rc::Rc;
use std::cell::RefCell;

impl Solution {
    pub fn postorder(root: Option<Rc<RefCell<Node>>>) -> Vec<i32> {
        let mut res = vec![];
        Self::dfs(root, &mut res);
        res
    }

    fn dfs(root: Option<Rc<RefCell<Node>>>, list: &mut Vec<i32>) {
        match root {
            None => {}
            Some(node) => {
                let node = node.borrow();
                for c in &node.children {
                    Self::dfs(Some(c.clone()), list);
                }
                list.push(node.val);
            }
        }
    }
}
