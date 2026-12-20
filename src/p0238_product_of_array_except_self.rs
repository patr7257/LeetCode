//! 238. Product of Array Except Self
//!
//! ```text
//! 238. Product of Array Except Self
//!
//! Given an integer array nums, return an array answer such that answer[i] is equal to the product of all the elements of nums except nums[i].
//!
//! The product of any prefix or suffix of nums is guaranteed to fit in a 32-bit integer.
//!
//! You must write an algorithm that runs in O(n) time and without using the division operation.
//!
//!
//! Example 1:
//!
//! Input: nums = [1,2,3,4]
//! Output: [24,12,8,6]
//! Example 2:
//!
//! Input: nums = [-1,1,0,-3,3]
//! Output: [0,0,9,0,0]
//!
//!
//! Constraints:
//!
//! 2 <= nums.length <= 105
//! -30 <= nums[i] <= 30
//! The input is generated such that answer[i] is guaranteed to fit in a 32-bit integer.
//!
//!
//! Follow up: Can you solve the problem in O(1) extra space complexity? (The output array does not count as extra space for space complexity analysis.)
//! ```

pub struct Solution;

impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut answer = vec![1; n];
        for i in 1..n {
            answer[i] = answer[i - 1] * nums[i - 1];
        }
        let mut suffix = 1;
        for i in (0..n).rev() {
            answer[i] *= suffix;
            suffix *= nums[i];
        }
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        assert_eq!(
            Solution::product_except_self(vec![1, 2, 3, 4]),
            vec![24, 12, 8, 6]
        );
        assert_eq!(
            Solution::product_except_self(vec![-1, 1, 0, -3, 3]),
            vec![0, 0, 9, 0, 0]
        );
    }
}
