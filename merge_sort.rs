/// Merge sort implementation that takes a vector of vectors of f32 scores
/// and returns the top-k scores in descending order
fn merge_sort(scores: Vec<Vec<f32>>, topk: usize) -> Vec<f32> {
    // First, flatten all scores into a single vector
    let mut all_scores: Vec<f32> = scores.into_iter().flatten().collect();
    
    // If we have fewer scores than topk, return all scores sorted
    if all_scores.len() <= topk {
        merge_sort_recursive(&mut all_scores);
        all_scores.reverse(); // Reverse to get descending order
        return all_scores;
    }
    
    // Sort all scores using merge sort
    merge_sort_recursive(&mut all_scores);
    
    // Reverse to get descending order and take top-k
    all_scores.reverse();
    all_scores.into_iter().take(topk).collect()
}

/// Recursive merge sort implementation for Vec<f32>
fn merge_sort_recursive(arr: &mut [f32]) {
    if arr.len() <= 1 {
        return;
    }
    
    let mid = arr.len() / 2;
    
    // Sort left half
    merge_sort_recursive(&mut arr[0..mid]);
    
    // Sort right half
    merge_sort_recursive(&mut arr[mid..]);
    
    // Merge the sorted halves
    merge(arr, mid);
}

/// Merge two sorted halves of an array
fn merge(arr: &mut [f32], mid: usize) {
    let left = arr[0..mid].to_vec();
    let right = arr[mid..].to_vec();
    
    let mut i = 0; // Index for left array
    let mut j = 0; // Index for right array
    let mut k = 0; // Index for merged array
    
    // Merge elements in ascending order
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            arr[k] = left[i];
            i += 1;
        } else {
            arr[k] = right[j];
            j += 1;
        }
        k += 1;
    }
    
    // Copy remaining elements from left array
    while i < left.len() {
        arr[k] = left[i];
        i += 1;
        k += 1;
    }
    
    // Copy remaining elements from right array
    while j < right.len() {
        arr[k] = right[j];
        j += 1;
        k += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_sort_basic() {
        let scores = vec![
            vec![3.5, 1.2, 4.8],
            vec![2.1, 5.9, 0.7],
            vec![4.2, 3.1]
        ];
        let result = merge_sort(scores, 3);
        assert_eq!(result, vec![5.9, 4.8, 4.2]);
    }

    #[test]
    fn test_merge_sort_topk_larger_than_total() {
        let scores = vec![
            vec![3.5, 1.2],
            vec![2.1]
        ];
        let result = merge_sort(scores, 10);
        assert_eq!(result, vec![3.5, 2.1, 1.2]);
    }

    #[test]
    fn test_merge_sort_empty_input() {
        let scores: Vec<Vec<f32>> = vec![];
        let result = merge_sort(scores, 5);
        assert_eq!(result, vec![]);
    }

    #[test]
    fn test_merge_sort_single_vector() {
        let scores = vec![vec![7.5, 2.3, 9.1, 4.6, 1.8]];
        let result = merge_sort(scores, 3);
        assert_eq!(result, vec![9.1, 7.5, 4.6]);
    }

    #[test]
    fn test_merge_sort_topk_zero() {
        let scores = vec![vec![1.0, 2.0, 3.0]];
        let result = merge_sort(scores, 0);
        assert_eq!(result, vec![]);
    }

    #[test]
    fn test_merge_sort_duplicate_values() {
        let scores = vec![
            vec![3.0, 3.0, 1.0],
            vec![3.0, 2.0]
        ];
        let result = merge_sort(scores, 3);
        assert_eq!(result, vec![3.0, 3.0, 3.0]);
    }
}

fn main() {
    // Example usage
    let scores = vec![
        vec![3.5, 1.2, 4.8, 2.3],
        vec![2.1, 5.9, 0.7, 3.4],
        vec![4.2, 3.1, 1.8, 6.5],
        vec![0.9, 2.7, 4.1]
    ];
    
    let top5 = merge_sort(scores, 5);
    println!("Top 5 scores: {:?}", top5);
    
    // Expected output: [6.5, 5.9, 4.8, 4.2, 4.1]
}