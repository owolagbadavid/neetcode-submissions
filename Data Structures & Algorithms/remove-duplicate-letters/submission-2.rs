impl Solution {
    pub fn remove_duplicate_letters(s: String) -> String {
        let mut last_index = vec![0; 26];
        let mut seen = vec![false; 26];

        for (i, &b) in s.as_bytes().into_iter().enumerate() {
            last_index[(b - b'a') as usize] = i;
        }

        let mut stack: Vec<(usize, u8)> = Vec::with_capacity(s.len());

        for (i, &b) in s.as_bytes().into_iter().enumerate() {
            let index = (b - b'a') as usize;
            if seen[index] {
                continue;
            }
            
            while let Some(&(index, last)) = stack.last() && b < last 
                && last_index[(last - b'a') as usize] > i {
                    seen[(last - b'a') as usize] = false;
                    stack.pop();
            }

            stack.push((i, b));
            seen[index] = true;
        }

        stack.iter().map(|e| e.1 as char).collect()
    }
}
