impl Solution {
    pub fn sum_subarray_mins(arr: Vec<i32>) -> i32 {
        let mut res = 0;
        let mut stack: Vec<(usize, usize)> = vec![];

        for (i, &n) in arr.iter().enumerate() {
            let n = n as usize;
            while !stack.is_empty() && stack.last().unwrap().1 > n {
                let (index, num) = stack.pop().unwrap();
                let prev = stack.last().map_or(0, |e| e.0);
                res += (i - index) * num * (index - prev + if stack.is_empty() {1} else {0});
            }

            stack.push((i, n));
        }

        for i in 0..stack.len() {
            let (index, n) = stack[i];

            if i == 0 {
                res += (index + 1) * n * (arr.len() - index);
            } else {
                res += (index - stack[i - 1].0) * n * (arr.len() - index);
            }
        }

        (res % 1000000007) as i32
    }
}
