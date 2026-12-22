impl Solution {
    pub fn clear_digits(s: String) -> String {
        let mut stack = String::new();

        for c in s.chars() {
            if c.is_digit(10) {
                stack.pop();
            } else {
                stack.push(c);
            }
        }

        stack
    }
}
