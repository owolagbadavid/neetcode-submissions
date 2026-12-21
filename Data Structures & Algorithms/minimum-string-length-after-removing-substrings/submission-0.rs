impl Solution {
    pub fn min_length(s: String) -> i32 {
        let mut stack = String::new();

        for c in s.chars() {
            stack.push(c);
            let mut len = stack.len();
            while len > 1 && (&stack[len-2..len] == "AB" || &stack[len-2..len] == "CD") {
                stack.pop();
                stack.pop();
                len = stack.len();
            }
        }

        stack.len() as i32
    }
}
