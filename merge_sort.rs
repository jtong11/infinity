use std::collections::BinaryHeap;
use std::cmp::Reverse;

/// Merges multiple sorted vectors and returns the top-k smallest elements
/// 
/// # Arguments
/// * `scores` - A vector of sorted vectors (each inner vector should be sorted in ascending order)
/// * `topk` - The number of top (smallest) elements to return
/// 
/// # Returns
/// A vector containing the top-k smallest elements in ascending order
/// 
/// # Example
/// ```
/// let scores = vec![
///     vec![1.0, 3.0, 5.0],
///     vec![2.0, 4.0, 6.0],
///     vec![0.5, 7.0, 8.0],
/// ];
/// let result = merge_sort(scores, 4);
/// assert_eq!(result, vec![0.5, 1.0, 2.0, 3.0]);
/// ```
fn merge_sort(scores: Vec<Vec<f32>>, topk: usize) -> Vec<f32> {
    if scores.is_empty() || topk == 0 {
        return Vec::new();
    }

    // Use a min-heap to efficiently merge the sorted lists
    // Each element in the heap is (value, list_index, element_index)
    let mut heap = BinaryHeap::new();
    
    // Initialize heap with the first element from each non-empty list
    for (list_idx, list) in scores.iter().enumerate() {
        if !list.is_empty() {
            // Use Reverse to make it a min-heap (BinaryHeap is max-heap by default)
            heap.push(Reverse((list[0], list_idx, 0)));
        }
    }
    
    let mut result = Vec::with_capacity(topk);
    
    // Extract minimum elements and add next elements from the same list
    while result.len() < topk && !heap.is_empty() {
        if let Some(Reverse((value, list_idx, elem_idx))) = heap.pop() {
            result.push(value);
            
            // Add the next element from the same list if it exists
            if elem_idx + 1 < scores[list_idx].len() {
                heap.push(Reverse((
                    scores[list_idx][elem_idx + 1],
                    list_idx,
                    elem_idx + 1
                )));
            }
        }
    }
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_merge() {
        let scores = vec![
            vec![1.0, 3.0, 5.0],
            vec![2.0, 4.0, 6.0],
            vec![0.5, 7.0, 8.0],
        ];
        let result = merge_sort(scores, 4);
        assert_eq!(result, vec![0.5, 1.0, 2.0, 3.0]);
    }

    #[test]
    fn test_empty_input() {
        let scores: Vec<Vec<f32>> = vec![];
        let result = merge_sort(scores, 5);
        assert_eq!(result, vec![]);
    }

    #[test]
    fn test_topk_zero() {
        let scores = vec![vec![1.0, 2.0, 3.0]];
        let result = merge_sort(scores, 0);
        assert_eq!(result, vec![]);
    }

    #[test]
    fn test_single_list() {
        let scores = vec![vec![1.0, 2.0, 3.0, 4.0, 5.0]];
        let result = merge_sort(scores, 3);
        assert_eq!(result, vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn test_topk_larger_than_total() {
        let scores = vec![
            vec![1.0, 3.0],
            vec![2.0, 4.0],
        ];
        let result = merge_sort(scores, 10);
        assert_eq!(result, vec![1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn test_empty_lists_mixed() {
        let scores = vec![
            vec![],
            vec![1.0, 3.0],
            vec![],
            vec![2.0, 4.0],
        ];
        let result = merge_sort(scores, 3);
        assert_eq!(result, vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn test_duplicate_values() {
        let scores = vec![
            vec![1.0, 1.0, 3.0],
            vec![1.0, 2.0, 4.0],
        ];
        let result = merge_sort(scores, 4);
        assert_eq!(result, vec![1.0, 1.0, 1.0, 2.0]);
    }
}

fn main() {
    // Example usage
    let scores = vec![
        vec![1.0, 3.0, 5.0, 7.0],
        vec![2.0, 4.0, 6.0, 8.0],
        vec![0.5, 1.5, 9.0, 10.0],
    ];
    
    let top5 = merge_sort(scores, 5);
    println!("Top 5 elements: {:?}", top5);
    // Output: Top 5 elements: [0.5, 1.0, 1.5, 2.0, 3.0]
}