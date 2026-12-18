fn daily_return(previous: f64, current: f64) -> Option<f64> {
    if previous <= 0.0 || current <= 0.0 {
        return None;
    }

    Some((current - previous) / previous * 100.0)
}

fn main() {
    match daily_return(100.0, 90.0) {
        Some(move_percent) => println!("Fictional daily move: {move_percent}%"),
        None => println!("Invalid closing value"),
    }
}
