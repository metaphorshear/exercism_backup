use std::collections::HashSet;

pub fn sum_of_multiples(limit: u32, factors: &[u32]) -> u32 {
    factors.iter().map(
        |factor| (1..limit).map(move |i| i*factor).take_while(|n| n < &limit)
    ).flatten().collect::<HashSet<u32>>().iter().sum()
}
