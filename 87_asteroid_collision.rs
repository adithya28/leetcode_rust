// Problem: Asteroid Collision (Medium)
// Positive asteroids move right, negative move left. Equal sizes destroy each other.
// Simulate and return the asteroids left at the end. (86 is used, this is 87)

fn asteroid_collision(asteroids: Vec<i32>) -> Vec<i32> {
    let mut stack: Vec<i32> = Vec::new();

    for a in asteroids {
        let mut alive = true;

        // collide while the new asteroid moves left into a right-moving one
        while alive && a < 0 && stack.len() > 0 && *stack.last().unwrap() > 0 {
            let top = *stack.last().unwrap();

            if top < -a {
                // top explodes, new asteroid keeps going
                stack.pop();
            } else if top == -a {
                // both explode
                stack.pop();
                alive = false;
            } else {
                // new asteroid explodes
                alive = false;
            }
        }

        if alive {
            stack.push(a);
        }
    }

    return stack;
}

fn main() {
    println!("{:?}", asteroid_collision(vec![5, 10, -5])); // [5, 10]
    println!("{:?}", asteroid_collision(vec![8, -8])); // []
    println!("{:?}", asteroid_collision(vec![10, 2, -5])); // [10]
}
