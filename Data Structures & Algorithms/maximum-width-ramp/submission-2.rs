impl Solution {
    pub fn max_width_ramp(nums: Vec<i32>) -> i32 {
        let mut max_r = vec![0; nums.len()];
        let mut max = 0;
        for (i, n) in nums.iter().enumerate().rev() {
            max = max.max(*n);
            max_r[i] = max;
        }

        let mut res = 0;
        let mut l = 0;

        for r in 0..nums.len() {
            while nums[l] > max_r[r] {
                l += 1;
            }

            res = res.max(r - l)
        }

        res as i32
    }
}
