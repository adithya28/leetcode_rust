// Problem: Jump Game (Medium)
// Each value is how far you can jump forward. Can you reach the last index?

fn can_jump(nums: Vec<i32>) -> bool {
    let mut farthest = 0;

    for i in 0..nums.len() {
        if i > farthest {
            return false; // we cannot reach index i
        }
        let reach = i as i32 + nums[i];
        if reach > farthest {
            farthest = reach;
        }
    }

    return true;
}

fn main() {
    println!("{}", can_jump(vec![2, 3, 1, 1, 4])); // true
    println!("{}", can_jump(vec![3, 2, 1, 0, 4])); // false
}
