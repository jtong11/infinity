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

fn main() {
    // Example: Create multiple sorted score lists (sorted in descending order for optimal performance)
    let mut scores = Vec::new();
    
    // Create 20 lists with 1000 scores each (total 20,000 scores)
    for list_id in 0..20 {
        let mut list = Vec::new();
        for i in 0..1000 {
            // Generate scores in descending order within each list
            let base_score = 20000.0 - (list_id * 1000 + i) as f32;
            // Add some variation between lists
            let score = base_score + (list_id as f32 * 0.1);
            list.push(score);
        }
        scores.push(list);
    }
    
    println!("Created {} sorted score lists", scores.len());
    println!("Total scores: {}", scores.iter().map(|list| list.len()).sum::<usize>());
    
    // Show first few scores from each list to verify they're sorted
    println!("\nFirst 3 scores from each list:");
    for (i, list) in scores.iter().take(3).enumerate() {
        println!("List {}: {:?}", i, &list[..3.min(list.len())]);
    }
    
    // Get top 10,000 scores
    let start_time = std::time::Instant::now();
    let top_10k = merge_sort(scores, 10000);
    let duration = start_time.elapsed();
    
    println!("\n=== Results ===");
    println!("Found top {} scores in {:?}", top_10k.len(), duration);
    println!("Top 10 scores: {:?}", &top_10k[..10]);
    println!("Scores 9990-9999: {:?}", &top_10k[9990..10000]);
    
    // Verify the result is properly sorted in descending order
    let mut is_sorted = true;
    for i in 0..top_10k.len()-1 {
        if top_10k[i] < top_10k[i+1] {
            is_sorted = false;
            break;
        }
    }
    println!("Result is properly sorted: {}", is_sorted);
    
    // Performance comparison: what if we had fewer, larger lists?
    println!("\n=== Performance Comparison ===");
    
    // Test with 5 lists of 4000 elements each
    let mut large_lists = Vec::new();
    for list_id in 0..5 {
        let mut list = Vec::new();
        for i in 0..4000 {
            let score = 20000.0 - (list_id * 4000 + i) as f32;
            list.push(score);
        }
        large_lists.push(list);
    }
    
    let start_time = std::time::Instant::now();
    let top_10k_large = merge_sort(large_lists, 10000);
    let duration_large = start_time.elapsed();
    
    println!("5 large lists (4000 each): {:?}", duration_large);
    println!("20 small lists (1000 each): {:?}", duration);
    println!("Results match: {}", top_10k[..100] == top_10k_large[..100]);
}