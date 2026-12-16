// Problem: Merge Intervals (Medium)
// Overlapping intervals should be merged into one.

fn merge(intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    // sort by start value
    let mut sorted = intervals.clone();
    sorted.sort_by(|a, b| a[0].cmp(&b[0]));

    let mut result: Vec<Vec<i32>> = Vec::new();

    for interval in sorted {
        if result.len() == 0 {
            result.push(interval);
        } else {
            let last = result.last().unwrap();
            if interval[0] <= last[1] {
                // overlaps: extend the last interval if needed
                if interval[1] > last[1] {
                    let end = interval[1];
                    result.last_mut().unwrap()[1] = end;
                }
            } else {
                result.push(interval);
            }
        }
    }

    return result;
}

fn main() {
    let result = merge(vec![vec![1, 3], vec![2, 6], vec![8, 10], vec![15, 18]]);
    for interval in result {
        println!("{:?}", interval); // [1,6] [8,10] [15,18]
    }
}
