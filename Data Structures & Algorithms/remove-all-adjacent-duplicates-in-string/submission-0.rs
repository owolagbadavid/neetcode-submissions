impl Solution {
    pub fn remove_duplicates(s: String) -> String {
        let mut stack = Vec::with_capacity(s.len());

        for c in s.as_bytes() {
            if !stack.is_empty() && c == stack.last().unwrap() {
                stack.pop();
            } else {
                stack.push(*c);
            }
        }

        String::from_utf8(stack.into_iter().collect()).unwrap()
    }
}
