impl Solution {
    
    pub fn find_min(nums: Vec<i32>) -> i32 {
        let mut left = 0;
        let mut right = nums.len() - 1;
        let mut res = nums[0];

        while left <= right {
            if nums[left] < nums[right] {
                res = res.min(nums[left]);
                break;
            }
            let mut m = left.midpoint(right);
            res = res.min(nums[m]);
            if nums[m] >= nums[left] {
                left = m + 1;
            } else {
                right = m - 1;
            }
        }
        return res;
    }
}