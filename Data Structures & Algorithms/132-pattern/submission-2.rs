impl Solution {
    pub fn find132pattern(nums: Vec<i32>) -> bool {
        let mut stack: Vec<(i32, i32)> = vec![];
        let mut min = nums[0];

        for n in nums {
            while !stack.is_empty() && stack.last().unwrap().0 < n {
                stack.pop();
            }
            if let Some(&(last, min_at)) = stack.last() && n < last && n > min_at {
                return true;
            }
            stack.push((n, min));
            min = min.min(n);
        }

        false
    }
}
