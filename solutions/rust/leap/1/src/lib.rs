pub fn is_leap_year(x:i32) -> bool{
    if x % 4 != 0 { false } else { if x % 100 != 0 { true } else { if x % 400 != 0 { false } else {true} } }
}