//Due to the given constraints, using i64 makes sense for the worst case scenario
impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let tot: i64 = nums.iter().map(|&x| x as i64).sum(); //iter thru every elem to i64
        let mut left_sum: i64 = 0;
        let mut min_diff: i64 = i64::MAX;
        let mut ans: usize = 0;

        for i in 0..n{
            left_sum += nums[i] as i64;

            let l_avg = left_sum/(i as i64 + 1);

            let r_count = n - i - 1;

            let r_avg = if r_count == 0{
                0
            } else {
                (tot - left_sum)/r_count as i64
            };

            let diff = (l_avg - r_avg).abs();

            if diff < min_diff {
                min_diff = diff;
                ans = i;
            }
        }
        ans as i32
    }
}