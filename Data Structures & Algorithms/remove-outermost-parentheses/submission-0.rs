impl Solution {
    pub fn remove_outer_parentheses(s: String) -> String {
        let mut res = String::with_capacity(s.len());
        let mut stack = String::with_capacity(s.len());
        let mut open = 0;

        for c in s.chars() {
            if c == '(' {
                open += 1;
            } else {
                open -= 1;
            }
            stack.push(c);

            if !stack.is_empty() && open == 0 {
                let len = stack.len();
                for c in stack.chars().skip(1).take(len.saturating_sub(2)) {
                    res.push(c);
                }
                stack.clear();
            }
        }

        res
    }
}
