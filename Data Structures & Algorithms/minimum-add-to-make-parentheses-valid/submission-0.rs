impl Solution {
    pub fn min_add_to_make_valid(s: String) -> i32 {
        let mut res = 0;
        let mut open = 0;

        for c in s.chars() {
            if c == ')' {
                if open > 0 { open -= 1} else { res += 1 };
            } else {
                open += 1;
            }
        }


        res + open
    }
}
