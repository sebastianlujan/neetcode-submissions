impl Solution {
    pub fn find_max_consecutive_ones(nums: Vec<i32>) -> i32 {
        let mut count = 0;
        let mut maxCount = 0;

        for n in nums {
            if n == 0 {
                count = 0;
            }

            if n == 1 {
                count += 1;
            }

            maxCount = maxCount.max(count);
        }
        maxCount
    }
}
