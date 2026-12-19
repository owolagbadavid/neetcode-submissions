impl Solution {
    pub fn remove_duplicates(s: String, k: i32) -> String {
        let mut stack = String::new();
        let k = k as usize;

        for c in s.chars() {
            stack.push(c);
            let len = stack.len();
            if len >= k && stack[len-k..len] == c.to_string().repeat(k) {
                for _ in 0..k {
                    stack.pop();
                }
            }
        }

        stack
    }
}
