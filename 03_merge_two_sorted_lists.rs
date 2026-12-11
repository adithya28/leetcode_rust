// Problem: Merge Two Sorted Lists (Easy)
// Merge two sorted arrays into one sorted array.

fn merge_sorted(a: Vec<i32>, b: Vec<i32>) -> Vec<i32> {
    let mut result: Vec<i32> = Vec::new();
    let mut i = 0;
    let mut j = 0;

    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            result.push(a[i]);
            i = i + 1;
        } else {
            result.push(b[j]);
            j = j + 1;
        }
    }

    while i < a.len() {
        result.push(a[i]);
        i = i + 1;
    }
    while j < b.len() {
        result.push(b[j]);
        j = j + 1;
    }

    return result;
}

fn main() {
    let merged = merge_sorted(vec![1, 3, 5], vec![2, 4, 6]);
    println!("merged = {:?}", merged); // [1,2,3,4,5,6]
}
