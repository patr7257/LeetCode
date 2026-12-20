//! 2. Add Two Numbers
//!
//! ```text
//! 2. Add Two Numbers
//!
//! You are given two non-empty linked lists representing two non-negative integers. The digits are stored in reverse order, and each of their nodes contains a single digit. Add the two numbers and return the sum as a linked list.
//!
//! You may assume the two numbers do not contain any leading zero, except the number 0 itself.
//!
//!
//! Example 1:
//! "image.png"
//!
//! Input: l1 = [2,4,3], l2 = [5,6,4]
//! Output: [7,0,8]
//! Explanation: 342 + 465 = 807.
//! Example 2:
//!
//! Input: l1 = [0], l2 = [0]
//! Output: [0]
//! Example 3:
//!
//! Input: l1 = [9,9,9,9,9,9,9], l2 = [9,9,9,9]
//! Output: [8,9,9,9,0,0,0,1]
//!
//!
//! Constraints:
//!
//! The number of nodes in each linked list is in the range [1, 100].
//! 0 <= Node.val <= 9
//! It is guaranteed that the list represents a number that does not have leading zeros.
//! ```

use crate::list::ListNode;

pub struct Solution;

impl Solution {
    pub fn add_two_numbers(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let (mut a, mut b) = (l1, l2);
        let mut dummy = Box::new(ListNode::new(0));
        let mut tail = &mut dummy;
        let mut carry = 0;
        while a.is_some() || b.is_some() || carry > 0 {
            let mut sum = carry;
            if let Some(node) = a {
                sum += node.val;
                a = node.next;
            }
            if let Some(node) = b {
                sum += node.val;
                b = node.next;
            }
            tail.next = Some(Box::new(ListNode::new(sum % 10)));
            tail = tail.next.as_mut().unwrap();
            carry = sum / 10;
        }
        dummy.next
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::list::{from_vec, to_vec};

    #[test]
    fn examples() {
        let sum = Solution::add_two_numbers(from_vec(&[2, 4, 3]), from_vec(&[5, 6, 4]));
        assert_eq!(to_vec(&sum), vec![7, 0, 8]);
        let sum = Solution::add_two_numbers(from_vec(&[0]), from_vec(&[0]));
        assert_eq!(to_vec(&sum), vec![0]);
        let sum =
            Solution::add_two_numbers(from_vec(&[9, 9, 9, 9, 9, 9, 9]), from_vec(&[9, 9, 9, 9]));
        assert_eq!(to_vec(&sum), vec![8, 9, 9, 9, 0, 0, 0, 1]);
    }
}
