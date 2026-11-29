impl Solution {
    pub fn smallest_distance_pair(mut nums: Vec<i32>, k: i32) -> i32 {
        nums.sort();
        let (mut l, mut r) = (0, *nums.last().unwrap());

        while l < r {
            let m = (l + r) / 2;
            let (mut i, mut count) = (0, 0);
            for j in 0..nums.len() {
                while nums[j] - nums[i] > m {
                    i += 1;
                }
                count += j - i;
            }
            if (count as i32) < k {
                l = m + 1;
            } else {
                r = m;
            }
        }

        l
    }
}
