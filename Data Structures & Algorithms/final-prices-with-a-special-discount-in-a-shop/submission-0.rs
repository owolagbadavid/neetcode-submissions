impl Solution {
    pub fn final_prices(prices: Vec<i32>) -> Vec<i32> {
        let mut res = vec![0; prices.len()];

        let mut stack: Vec<(i32, usize)> = vec![];

        let mut i = 0;
        while !stack.is_empty() || i < prices.len() {
            while !stack.is_empty() && (i >= prices.len() || prices[i] <= stack.last().unwrap().0) {
                let (p, index) = stack.pop().unwrap();
                let minus = if i >= prices.len() { 0 } else { prices[i] };
                res[index] = p - minus;
            }
            if i < prices.len() {
                stack.push((prices[i], i));
            }
            i += 1;
        }

        res
    }
}
