impl Solution {
    pub fn count_fair_pairs(mut nums: Vec<i32>, lower: i32, upper: i32) -> i64 {
        nums.sort();

        let mut res = 0;

        for (i, &num) in nums.iter().enumerate() {
            let rest = &nums[i + 1..];
            let lo = rest.partition_point(|&x| x + num < lower);
            let hi = rest.partition_point(|&x| x + num <= upper);

            res += (hi - lo) as i64;
        }

        res
    }
}
