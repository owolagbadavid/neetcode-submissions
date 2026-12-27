impl Solution {
    pub fn score_of_parentheses(s: String) -> i32 {
        let mut stack = vec![0];

        for c in s.chars() {
            if c == '(' {
               stack.push(0);
            } else {
                let res = stack.pop().unwrap();
                let last = stack.last_mut().unwrap();

                if res > 0 {
                    *last += 2 * res;
                } else {
                    *last += 1;
                }
            }
        }

        stack[0]
    }
}
