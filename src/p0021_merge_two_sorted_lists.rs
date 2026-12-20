//! 21. Merge Two Sorted Lists
//!
//! ```text
//! 21. Merge Two Sorted Lists
//!
//! You are given the heads of two sorted linked lists list1 and list2.
//!
//! Merge the two lists into one sorted list. The list should be made by splicing together the nodes of the first two lists.
//!
//! Return the head of the merged linked list.
//!
//!
//! Example 1:
//!
//! Input: list1 = [1,2,4], list2 = [1,3,4]
//! Output: [1,1,2,3,4,4]
//! Example 2:
//!
//! Input: list1 = [], list2 = []
//! Output: []
//! Example 3:
//!
//! Input: list1 = [], list2 = [0]
//! Output: [0]
//!
//!
//! Constraints:
//!
//! The number of nodes in both lists is in the range [0, 50].
//! -100 <= Node.val <= 100
//! Both list1 and list2 are sorted in non-decreasing order.
//! ```

use crate::list::ListNode;

pub struct Solution;

impl Solution {
    pub fn merge_two_lists(
        list1: Option<Box<ListNode>>,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        match (list1, list2) {
            (None, rest) | (rest, None) => rest,
            (Some(mut a), Some(mut b)) => {
                if a.val <= b.val {
                    a.next = Self::merge_two_lists(a.next.take(), Some(b));
                    Some(a)
                } else {
                    b.next = Self::merge_two_lists(Some(a), b.next.take());
                    Some(b)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::list::{from_vec, to_vec};

    #[test]
    fn examples() {
        let merged = Solution::merge_two_lists(from_vec(&[1, 2, 4]), from_vec(&[1, 3, 4]));
        assert_eq!(to_vec(&merged), vec![1, 1, 2, 3, 4, 4]);
        assert_eq!(
            to_vec(&Solution::merge_two_lists(None, None)),
            Vec::<i32>::new()
        );
        assert_eq!(
            to_vec(&Solution::merge_two_lists(None, from_vec(&[0]))),
            vec![0]
        );
    }
}
