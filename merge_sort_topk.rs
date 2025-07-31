use std::collections::BinaryHeap;
use std::cmp::Ordering;

// Custom wrapper for f32 to implement Ord
#[derive(PartialEq, PartialOrd)]
struct OrderedFloat(f32);

impl Eq for OrderedFloat {}

impl Ord for OrderedFloat {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.partial_cmp(&other.0).unwrap_or(Ordering::Equal)
    }
}

/// Efficiently merge multiple sorted lists to get the top K largest scores.
/// 
/// # Arguments
/// * `scores` - Vector of sorted vectors (each sorted in descending order for best performance)
/// * `topk` - Number of top scores to return
/// 
/// # Returns
/// Vector of top K scores in descending order
/// 
/// # Example
/// ```
/// let scores = vec![
///     vec![10.0, 8.0, 6.0, 4.0],
///     vec![9.0, 7.0, 5.0, 3.0],
///     vec![11.0, 2.0, 1.0],
/// ];
/// let result = merge_sort(scores, 5);
/// // Returns approximately [11.0, 10.0, 9.0, 8.0, 7.0]
/// ```
pub fn merge_sort(scores: Vec<Vec<f32>>, topk: usize) -> Vec<f32> {
    if scores.is_empty() || topk == 0 {
        return Vec::new();
    }

    // Use a min-heap to keep track of the top K scores
    let mut heap: BinaryHeap<std::cmp::Reverse<OrderedFloat>> = BinaryHeap::new();
    
    // Iterate through all scores in all lists
    for score_list in scores {
        for score in score_list {
            if heap.len() < topk {
                // If we haven't reached K elements yet, just add the score
                heap.push(std::cmp::Reverse(OrderedFloat(score)));
            } else if let Some(std::cmp::Reverse(OrderedFloat(min_score))) = heap.peek() {
                // If current score is larger than the smallest in our top K
                if score > *min_score {
                    heap.pop(); // Remove the smallest
                    heap.push(std::cmp::Reverse(OrderedFloat(score))); // Add the new larger score
                }
            }
        }
    }
    
    // Extract all scores from heap and sort in descending order
    let mut result: Vec<f32> = heap.into_iter().map(|std::cmp::Reverse(OrderedFloat(score))| score).collect();
    result.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    
    result
}

/// Optimized version for when input lists are already sorted in descending order.
/// This version uses a priority queue to merge the sorted lists more efficiently.
/// 
/// # Arguments
/// * `scores` - Vector of sorted vectors (must be sorted in descending order)
/// * `topk` - Number of top scores to return
/// 
/// # Returns
/// Vector of top K scores in descending order
pub fn merge_sort_optimized(scores: Vec<Vec<f32>>, topk: usize) -> Vec<f32> {
    if scores.is_empty() || topk == 0 {
        return Vec::new();
    }
    
    // Priority queue to store (score, list_index, element_index)
    let mut pq: BinaryHeap<(OrderedFloat, usize, usize)> = BinaryHeap::new();
    
    // Initialize the priority queue with the first element from each non-empty list
    for (list_idx, score_list) in scores.iter().enumerate() {
        if !score_list.is_empty() {
            pq.push((OrderedFloat(score_list[0]), list_idx, 0));
        }
    }
    
    let mut result = Vec::with_capacity(topk);
    
    // Extract top K elements
    while result.len() < topk && !pq.is_empty() {
        if let Some((OrderedFloat(score), list_idx, elem_idx)) = pq.pop() {
            result.push(score);
            
            // Add the next element from the same list if it exists
            if elem_idx + 1 < scores[list_idx].len() {
                let next_score = scores[list_idx][elem_idx + 1];
                pq.push((OrderedFloat(next_score), list_idx, elem_idx + 1));
            }
        }
    }
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_sort_basic() {
        let scores = vec![
            vec![10.0, 8.0, 6.0, 4.0],
            vec![9.0, 7.0, 5.0, 3.0],
            vec![11.0, 2.0, 1.0],
        ];
        let result = merge_sort(scores, 5);
        assert_eq!(result.len(), 5);
        
        // Check that result is sorted in descending order
        for i in 0..result.len()-1 {
            assert!(result[i] >= result[i+1]);
        }
        
        // Check that we got the top 5 scores
        let expected_top_scores = vec![11.0, 10.0, 9.0, 8.0, 7.0];
        assert_eq!(result, expected_top_scores);
    }

    #[test]
    fn test_merge_sort_optimized() {
        let scores = vec![
            vec![11.0, 8.0, 6.0, 4.0], // sorted descending
            vec![10.0, 7.0, 5.0, 3.0], // sorted descending
            vec![9.0, 2.0, 1.0],       // sorted descending
        ];
        let result = merge_sort_optimized(scores, 5);
        assert_eq!(result.len(), 5);
        
        // Check that result is sorted in descending order
        for i in 0..result.len()-1 {
            assert!(result[i] >= result[i+1]);
        }
        
        let expected = vec![11.0, 10.0, 9.0, 8.0, 7.0];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_empty_input() {
        let scores: Vec<Vec<f32>> = vec![];
        let result = merge_sort(scores, 10);
        assert!(result.is_empty());
    }

    #[test]
    fn test_topk_larger_than_total() {
        let scores = vec![
            vec![5.0, 3.0],
            vec![4.0, 2.0],
        ];
        let result = merge_sort(scores, 10);
        assert_eq!(result.len(), 4);
        assert_eq!(result, vec![5.0, 4.0, 3.0, 2.0]);
    }

    #[test]
    fn test_topk_10000() {
        // Test with the specific requirement of top 10000
        let mut large_scores = Vec::new();
        
        // Create 5 lists of 3000 elements each (15000 total)
        for list_id in 0..5 {
            let mut list = Vec::new();
            for i in 0..3000 {
                // Create scores that are sorted within each list
                list.push((15000.0 - (list_id * 3000 + i) as f32) + (list_id as f32 * 0.1));
            }
            large_scores.push(list);
        }
        
        let result = merge_sort(large_scores, 10000);
        assert_eq!(result.len(), 10000);
        
        // Verify it's sorted in descending order
        for i in 0..result.len()-1 {
            assert!(result[i] >= result[i+1], "Not sorted at index {}: {} < {}", i, result[i], result[i+1]);
        }
    }
}

fn main() {
    // Example usage
    let scores = vec![
        vec![15.0, 12.0, 9.0, 6.0, 3.0],
        vec![14.0, 11.0, 8.0, 5.0, 2.0],
        vec![13.0, 10.0, 7.0, 4.0, 1.0],
    ];
    
    println!("Input scores:");
    for (i, list) in scores.iter().enumerate() {
        println!("List {}: {:?}", i, list);
    }
    
    let top5 = merge_sort(scores.clone(), 5);
    println!("\nTop 5 scores: {:?}", top5);
    
    let top10000 = merge_sort(scores, 10000);
    println!("Requested top 10000, got {} scores", top10000.len());
    
    // Example with larger dataset for performance testing
    println!("\n--- Performance Test ---");
    let mut large_dataset = Vec::new();
    for i in 0..100 {
        let mut list = Vec::new();
        for j in 0..1000 {
            list.push((100000.0 - (i * 1000 + j) as f32) + (i as f32 * 0.01));
        }
        large_dataset.push(list);
    }
    
    let start = std::time::Instant::now();
    let result = merge_sort(large_dataset, 10000);
    let duration = start.elapsed();
    
    println!("Processed {} lists with 1000 elements each", 100);
    println!("Found top 10000 in {:?}", duration);
    println!("Top 10 scores: {:?}", &result[..10.min(result.len())]);
}