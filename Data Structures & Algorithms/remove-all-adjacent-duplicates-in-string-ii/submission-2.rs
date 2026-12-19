impl Solution {
    pub fn remove_duplicates(s: String, k: i32) -> String {
        let mut stack: Vec<(char, i32)> = vec![];

        for c in s.chars() {
            let mut len = 1;
            if !stack.is_empty() && stack.last().unwrap().0 == c {
                len += stack.last().unwrap().1;
            }
            if len == k {
                stack.pop();
            } else if len > 1 {
                stack.last_mut().unwrap().1 = len;
            } else {
                stack.push((c, len));
            }
        }

        stack.iter().map(|e| e.0.to_string().repeat(e.1 as usize)).collect()
    }
}
