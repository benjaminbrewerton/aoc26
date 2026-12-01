use std::collections::HashMap;


pub fn day1(input: &str) {
    let ids: Vec<u32> = input.split("\n")
        .filter(|id| !id.is_empty())
        .map(|id| id.parse::<u32>().unwrap())
        .collect();

    let mut id_counts = HashMap::new();
    
    for id in ids {
        *id_counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted_ids: Vec<_> = id_counts.iter()
        .collect();
    sorted_ids.sort_unstable_by(|(_, a), (_, b)| b.cmp(a)); // Sort in descending order

    let top_3: Vec<&u32> = sorted_ids.iter()
        .take(3)
        .map(|(id, _)| *id)
        .collect();
    println!("Found top 3 values: {:?}", top_3);
    let xed_top3: u32 = top_3.iter()
        .map(|x| *x)
        .product();
    println!("Got top 3 multiplied value of: {}", xed_top3);

    let bottom_3: Vec<&u32> = sorted_ids.iter()
        .rev()
        .take(3)
        .map(|(id, _)| *id)
        .collect();
    println!("Found bottom 3 values: {:?}", bottom_3);
    let xed_bot3: u32 = bottom_3.iter()
        .map(|x| *x)
        .product();
    println!("Got bottom 3 multiplied value of: {}", xed_bot3);        
}