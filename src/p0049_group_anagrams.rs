//! 49. Group Anagrams
//!
//! ```text
//! 49. Group Anagrams
//!
//! Given an array of strings strs, group the anagrams together. You can return the answer in any order.
//!
//!
//! Example 1:
//!
//! Input: strs = ["eat","tea","tan","ate","nat","bat"]
//! Output: [["bat"],["nat","tan"],["ate","eat","tea"]]
//! Explanation:
//! There is no string in strs that can be rearranged to form "bat".
//! The strings "nat" and "tan" are anagrams as they can be rearranged to form each other.
//! The strings "ate", "eat", and "tea" are anagrams as they can be rearranged to form each other.
//! Example 2:
//!
//! Input: strs = [""]
//! Output: [[""]]
//! Example 3:
//!
//! Input: strs = ["a"]
//! Output: [["a"]]
//!
//!
//! Constraints:
//!
//! 1 <= strs.length <= 104
//! 0 <= strs[i].length <= 100
//! strs[i] consists of lowercase English letters.
//! ```

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups: HashMap<[u8; 26], Vec<String>> = HashMap::new();
        for s in strs {
            let mut key = [0u8; 26];
            for b in s.bytes() {
                key[(b - b'a') as usize] += 1;
            }
            groups.entry(key).or_default().push(s);
        }
        groups.into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        let normalize = |mut groups: Vec<Vec<String>>| {
            for g in &mut groups {
                g.sort();
            }
            groups.sort();
            groups
        };
        let input = ["eat", "tea", "tan", "ate", "nat", "bat"]
            .map(String::from)
            .to_vec();
        let expected = vec![vec!["ate", "eat", "tea"], vec!["bat"], vec!["nat", "tan"]];
        let expected: Vec<Vec<String>> = expected
            .into_iter()
            .map(|g| g.into_iter().map(String::from).collect())
            .collect();
        assert_eq!(normalize(Solution::group_anagrams(input)), expected);
        assert_eq!(
            Solution::group_anagrams(vec!["".into()]),
            vec![vec![String::new()]]
        );
    }
}
