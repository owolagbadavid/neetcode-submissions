impl Solution {
    pub fn validate_stack_sequences(pushed: Vec<i32>, popped: Vec<i32>) -> bool {
        let mut stack = vec![];

        let mut i = 0;

        for p in pushed {
            stack.push(p);
            while !stack.is_empty() && popped[i] == *stack.last().unwrap() {
                stack.pop();
                i += 1;
            }
        }

        stack.is_empty()
    }
}
