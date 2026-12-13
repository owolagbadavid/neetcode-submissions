impl Solution {
    pub fn min_operations(logs: Vec<String>) -> i32 {
        logs.iter().fold(0, |acc, item| match item.as_str() {
            "../" => (acc - 1).max(0),
            "./" => acc,
            _ => acc + 1
        })
    }
}
