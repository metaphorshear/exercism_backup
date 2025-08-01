pub fn build_proverb(list: &[&str]) -> String {
    let mut result : String = String::new();
    for (x,y) in list.iter().zip(list.iter().skip(1)){
        result.push_str( &( format!("For want of a {} the {} was lost.\n", x, y) ) );
    }
    match list.first(){
        Some(x) => { result.push_str( &( format!("And all for the want of a {}.", x) ) ) },
        None => {}
    }
    result
}
