// Problem: Jump Game II (Medium)
// Find the minimum number of jumps needed to reach the last index.

fn jump(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n <= 1 {
        return 0;
    }

    let mut jumps = 0;
    let mut current_end = 0; // end of the current jump's reach
    let mut farthest = 0;

    for i in 0..(n - 1) {
        let reach = i as i32 + nums[i];
        if reach > farthest {
            farthest = reach;
        }

        if i == current_end as usize {
            jumps = jumps + 1;
            current_end = farthest;
            if current_end as usize >= n - 1 {
                break;
            }
        }
    }

    return jumps;
}

fn main() {
    println!("{}", jump(vec![2, 3, 1, 1, 4])); // 2
}
