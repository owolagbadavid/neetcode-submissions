impl Solution {
    pub fn remove_kdigits(num: String, k: i32) -> String {
        let mut stack: Vec<i32> = vec![];
        let mut k = k;

        for n in num.as_bytes() {
            let n = (n - b'0') as i32;

            while !stack.is_empty() && k > 0 && *stack.last().unwrap() > n {
                stack.pop();
                k -= 1;
            }
            stack.push(n);
        }

        while k > 0 {
            stack.pop();
            k -= 1;
        }

        let string = stack.iter().map(|e| e.to_string()).collect::<String>();
        let trimmed = string.trim_start_matches('0');

        if trimmed.is_empty() { String::from("0") } else { trimmed.to_string() }
    }
}
