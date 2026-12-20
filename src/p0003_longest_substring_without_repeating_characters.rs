//! 3. Longest Substring Without Repeating Characters
//!
//! ```text
//! 3. Longest Substring Without Repeating Characters
//!
//! Given a string s, find the length of the longest substring without duplicate characters.
//!
//!
//! Example 1:
//!
//! Input: s = "abcabcbb"
//! Output: 3
//! Explanation: The answer is "abc", with the length of 3.
//! Example 2:
//!
//! Input: s = "bbbbb"
//! Output: 1
//! Explanation: The answer is "b", with the length of 1.
//! Example 3:
//!
//! Input: s = "pwwkew"
//! Output: 3
//! Explanation: The answer is "wke", with the length of 3.
//! Notice that the answer must be a substring, "pwke" is a subsequence and not a substring.
//!
//!
//! Constraints:
//!
//! 0 <= s.length <= 5 * 104
//! s consists of English letters, digits, symbols and spaces.
//! ```

pub struct Solution;

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        let bytes = s.as_bytes();
        let mut last_seen = [usize::MAX; 256];
        let (mut left, mut best) = (0, 0);
        for (right, &c) in bytes.iter().enumerate() {
            let prev = last_seen[c as usize];
            if prev != usize::MAX && prev >= left {
                left = prev + 1;
            }
            last_seen[c as usize] = right;
            best = best.max(right - left + 1);
        }
        best as i32
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        assert_eq!(Solution::length_of_longest_substring("abcabcbb".into()), 3);
        assert_eq!(Solution::length_of_longest_substring("bbbbb".into()), 1);
        assert_eq!(Solution::length_of_longest_substring("pwwkew".into()), 3);
        assert_eq!(Solution::length_of_longest_substring("".into()), 0);
        assert_eq!(Solution::length_of_longest_substring("abba".into()), 2);
    }
}
