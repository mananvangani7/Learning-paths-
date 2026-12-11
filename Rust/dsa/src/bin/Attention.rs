fn score_keys(query:f64, keys: &[f64]) -> Vec<f64> {
    keys.iter().map(|&k| -((query - k).powi(2))).collect()}


fn main() {
    let keys = [2.0 , 5.0];
    let query = 4.0;
    println!("{:?}", score_keys(query, &keys));
}