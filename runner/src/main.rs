
fn main() {
    println!("{}", is_prime(4))
}

fn is_prime(i: usize) -> bool {
    if i <= 1 {
        return false;
    }
    for a in 2..i {
        if i % a == 0 {
            return false
        }
    }
    true
}

#[cfg(test)]
mod tests {
	use crate::is_prime;
	gen_tests::gen_tests!(1..10000000);
}
