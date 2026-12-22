impl Solution {
    pub fn clear_digits(s: String) -> String {
        let mut stack = String::with_capacity(s.len());

        for c in s.chars() {
            match c {
                '0'..='9' => {
                    stack.pop();
                }
                _ => {
                    stack.push(c);  
                }
            }
        }

        stack
    }
}
