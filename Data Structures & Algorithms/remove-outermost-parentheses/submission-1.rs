impl Solution {
    pub fn remove_outer_parentheses(s: String) -> String {
        let mut res = String::with_capacity(s.len());
        let mut open = 0;

        for c in s.chars() {
            if c == '(' {
                if open > 0 {
                    res.push(c);
                }
                open += 1;
            } else {
                open -= 1;
                if open > 0 {
                    res.push(c);
                }
            }
        }

        res
    }
}
