impl Solution {
    pub fn reverse_parentheses(s: String) -> String {
        let mut stack = String::new();

        for c in s.chars() {
            if c == ')' {
                let mut string = String::new();
                while let Some(el) = stack.pop() && el != '(' {
                    string.push(el);
                }
                stack.push_str(&string);
            } else {
                stack.push(c);
            }
        }

        stack
    }
}
