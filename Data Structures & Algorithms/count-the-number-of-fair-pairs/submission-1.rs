impl Solution {
    pub fn count_fair_pairs(mut nums: Vec<i32>, lower: i32, upper: i32) -> i64 {
        nums.sort();

        let mut res = 0;

        for (i, &num) in nums.iter().enumerate() {
            let mut lo = nums.partition_point(|&x| x + num < lower);
            let hi = nums.partition_point(|&x| x + num <= upper);
            lo = lo.max(i+1);

            for j in lo.max(i)..hi {
                let cand = nums[j] + num;
                if cand > upper {
                    break;
                } else {
                    res += 1;
                }
            }


        }

        res
    }
}
