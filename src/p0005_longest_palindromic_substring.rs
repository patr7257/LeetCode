//! 5. Longest Palindromic Substring
//!
//! ```text
//! 5. Longest Palindromic Substring
//!
//! Given a string s, return the longest palindromic substring in s.
//!
//!
//! Example 1:
//!
//! Input: s = "babad"
//! Output: "bab"
//! Explanation: "aba" is also a valid answer.
//! Example 2:
//!
//! Input: s = "cbbd"
//! Output: "bb"
//!
//!
//! Constraints:
//!
//! 1 <= s.length <= 1000
//! s consist of only digits and English letters.
//! ```

pub struct Solution;

impl Solution {
    pub fn longest_palindrome(s: String) -> String {
        let b = s.as_bytes();
        let expand = |mut l: isize, mut r: isize| -> usize {
            while l >= 0 && (r as usize) < b.len() && b[l as usize] == b[r as usize] {
                l -= 1;
                r += 1;
            }
            (r - l - 1) as usize
        };
        let (mut start, mut len) = (0, 0);
        for i in 0..b.len() {
            let best = expand(i as isize, i as isize).max(expand(i as isize, i as isize + 1));
            if best > len {
                len = best;
                start = i + 1 - best.div_ceil(2);
            }
        }
        s[start..start + len].to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        assert!(["bab", "aba"].contains(&Solution::longest_palindrome("babad".into()).as_str()));
        assert_eq!(Solution::longest_palindrome("cbbd".into()), "bb");
        assert_eq!(Solution::longest_palindrome("a".into()), "a");
    }
}
