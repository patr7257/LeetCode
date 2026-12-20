//! 125. Valid Palindrome
//!
//! ```text
//! 125. Valid Palindrome
//!
//! A phrase is a palindrome if, after converting all uppercase letters into lowercase letters and removing all non-alphanumeric characters, it reads the same forward and backward. Alphanumeric characters include letters and numbers.
//!
//! Given a string s, return true if it is a palindrome, or false otherwise.
//!
//!
//! Example 1:
//!
//! Input: s = "A man, a plan, a canal: Panama"
//! Output: true
//! Explanation: "amanaplanacanalpanama" is a palindrome.
//! Example 2:
//!
//! Input: s = "race a car"
//! Output: false
//! Explanation: "raceacar" is not a palindrome.
//! Example 3:
//!
//! Input: s = " "
//! Output: true
//! Explanation: s is an empty string "" after removing non-alphanumeric characters.
//! Since an empty string reads the same forward and backward, it is a palindrome.
//!
//!
//! Constraints:
//!
//! 1 <= s.length <= 2 * 105
//! s consists only of printable ASCII characters.
//! ```

pub struct Solution;

impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        let mut chars = s
            .bytes()
            .filter(u8::is_ascii_alphanumeric)
            .map(|b| b.to_ascii_lowercase());
        loop {
            match (chars.next(), chars.next_back()) {
                (Some(a), Some(b)) if a != b => return false,
                (Some(_), Some(_)) => {}
                _ => return true,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        assert!(Solution::is_palindrome(
            "A man, a plan, a canal: Panama".into()
        ));
        assert!(!Solution::is_palindrome("race a car".into()));
        assert!(Solution::is_palindrome(" ".into()));
        assert!(!Solution::is_palindrome("0P".into()));
    }
}
