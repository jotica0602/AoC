use std::{ collections::HashMap};

fn main() {
    let input = std::env::args().last().unwrap();
    let nums = input.trim().split("\n");
    let mut freqs = HashMap::new();
    for num in nums{
        freqs.entry(num)
            .and_modify(|freq| *freq+=1)
            .or_insert(1);
        }
    
    let mut sorted_freqs: Vec<(&str, i32)> = freqs.into_iter().collect();
    sorted_freqs.sort_by(|a,b| a.1.cmp(&b.1));

    println!("{}", sorted_freqs[sorted_freqs.len()-3..].iter().map(|(freq,_)| freq.parse::<i32>().unwrap()).reduce(|a,b| a*b).unwrap());
    println!("{}", sorted_freqs[0..3].iter().map(|(freq,_)| freq.parse::<i32>().unwrap()).reduce(|a,b| a*b).unwrap());
}