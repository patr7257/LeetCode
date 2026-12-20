//! 169. Majority Element
//!
//! ```text
//! 169. Majority Element
//!
//! Given an array nums of size n, return the majority element.
//!
//! The majority element is the element that appears more than n / 2 times. You may assume that the majority element always exists in the array.
//!
//!
//! Example 1:
//!
//! Input: nums = [3,2,3]
//! Output: 3
//! Example 2:
//!
//! Input: nums = [2,2,1,1,1,2,2]
//! Output: 2
//!
//!
//! Constraints:
//!
//! n == nums.length
//! 1 <= n <= 5 * 104
//! -109 <= nums[i] <= 109
//!
//!
//! Follow-up: Could you solve the problem in linear time and in O(1) space?
//! ```

pub struct Solution;

impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let (mut candidate, mut count) = (nums[0], 0);
        for n in nums {
            if count == 0 {
                candidate = n;
            }
            count += if n == candidate { 1 } else { -1 };
        }
        candidate
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        assert_eq!(Solution::majority_element(vec![3, 2, 3]), 3);
        assert_eq!(Solution::majority_element(vec![2, 2, 1, 1, 1, 2, 2]), 2);
    }
}
