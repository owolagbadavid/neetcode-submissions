struct NestedIterator {
    array: Vec<i32>,
    index: usize,
}
impl NestedIterator {
    fn new(nested_list: Vec<NestedInteger>) -> Self {
        let mut array = vec![];
        Self::extract(nested_list, &mut array);

        Self {
            array, index: 0,
        }
    }
    fn next(&mut self) -> i32 {
        let i = self.index;
        self.index += 1;
        self.array[i]
    }
    fn has_next(&mut self) -> bool {
        self.index < self.array.len()
    }

    fn extract(list: Vec<NestedInteger>, array: &mut Vec<i32>) {
        for n in list {
            match n {
                NestedInteger::Int(num) => {
                    array.push(num)
                }
                NestedInteger::List(items) => {
                    Self::extract(items, array)
                }
            }
        }
    }
}
