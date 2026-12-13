impl Solution {
    pub fn min_operations(logs: Vec<String>) -> i32 {
        let mut stack = 0usize;

        for log in logs {
            if log == "../" {
                stack = stack.saturating_sub(1);
            } else if log != "./" {
                stack += 1;
            }
        }

        stack as i32
    }
}
