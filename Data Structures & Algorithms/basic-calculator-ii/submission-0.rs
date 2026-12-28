impl Solution {
    pub fn calculate(s: String) -> i32 {
        let mut prev_op = '+';
        let mut stack = vec![0];
        let mut cur = String::new();

        let solve = |cur: &mut String, prev_op: &char, stack: &mut Vec<i32>| {
            let n = cur.parse::<i32>().unwrap();
            cur.clear();
            match prev_op {
                '+' => stack.push(n),
                '-' => stack.push(-n),
                '*' => *stack.last_mut().unwrap() *= n,
                '/' => *stack.last_mut().unwrap() /= n,
                _ => {}
            }
        };

        for c in s.chars() {
            match c {
                '+' | '-' | '/' | '*' => {
                    solve(&mut cur, &prev_op, &mut stack);
                    prev_op = c;
                }
                ' ' => {}
                _ => cur.push(c)
            }
        }
        solve(&mut cur, &prev_op, &mut stack);
        
        stack.iter().sum()
    }
}
