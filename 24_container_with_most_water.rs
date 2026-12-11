// Problem: Container With Most Water (Medium)
// Pick two lines so the area of water between them is maximum.

fn max_area(height: Vec<i32>) -> i32 {
    let mut left = 0;
    let mut right = height.len() - 1;
    let mut best = 0;

    while left < right {
        let width = (right - left) as i32;
        let h;
        if height[left] < height[right] {
            h = height[left];
        } else {
            h = height[right];
        }
        let area = width * h;
        if area > best {
            best = area;
        }

        if height[left] < height[right] {
            left = left + 1;
        } else {
            right = right - 1;
        }
    }

    return best;
}

fn main() {
    println!("{}", max_area(vec![1, 8, 6, 2, 5, 4, 8, 3, 7])); // 49
}
