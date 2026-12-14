impl Solution {
    pub fn make_good(s: String) -> String {
        let mut stack: Vec<u8> = vec![];

        for &b in s.as_bytes() {
            if stack.len() > 0 && 
            (
                stack.last().unwrap().saturating_sub(b) == 32 || 
                b.saturating_sub(*stack.last().unwrap()) == 32
            ) 
            {
                stack.pop();
            } else {
                stack.push(b);
            }
        }

        String::from_utf8(stack).unwrap()
    }
}
