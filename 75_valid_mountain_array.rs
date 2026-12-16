// Problem: Valid Mountain Array (Easy)
// A mountain array strictly increases then strictly decreases. Check it.

fn valid_mountain_array(arr: Vec<i32>) -> bool {
    let n = arr.len();
    if n < 3 {
        return false;
    }

    let mut i = 0;

    // walk up
    while i + 1 < n && arr[i] < arr[i + 1] {
        i = i + 1;
    }

    // the peak cannot be the first or last element
    if i == 0 || i == n - 1 {
        return false;
    }

    // walk down
    while i + 1 < n && arr[i] > arr[i + 1] {
        i = i + 1;
    }

    return i == n - 1;
}

fn main() {
    println!("{}", valid_mountain_array(vec![2, 1])); // false
    println!("{}", valid_mountain_array(vec![3, 5, 5])); // false
    println!("{}", valid_mountain_array(vec![0, 3, 2, 1])); // true
}
