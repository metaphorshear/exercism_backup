pub fn collatz(n: u64) -> Option<u64> {
    if n == 0 {
        return None;
    }
    let mut steps = 0;
    let mut x = n;
    while x != 1 {
        if x % 2 == 0 {
            x /= 2;
        } else {
            x = x.checked_mul(3)?;
            x = x.checked_add(1)?;
        }
        steps += 1;
    }
    Some(steps)
}
