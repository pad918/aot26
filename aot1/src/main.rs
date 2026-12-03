use std::{collections::HashMap, fs::read_to_string};



fn get_data(file_name: &str) -> HashMap<u32, u32>{
    let file_str = read_to_string(file_name).expect("No such file");
    let numbers = file_str.lines().map(|l| u32::from_str_radix(l, 10).expect("UNPARSABLE VALUE"));
    let mut scores: HashMap<u32, u32> = HashMap::new();
    for n in numbers{
        let last_val: u32 = if scores.contains_key(&n) {*scores.get(&n).expect("Err")} else {0};
        scores.insert(n, last_val+1);
    }
    return scores
}

fn get_multiplier(data: &HashMap<u32, u32>) -> u64{
    let mut a:Vec<u64> = data
        .iter()
        .map(|kv| *kv.0 as u64 | (*kv.1 as u64)<<32) 
        .collect();
    a.sort_by(|k1,k2| k2.cmp(k1));
    let vals: Vec<u64> = a.splice(0..3, 0..3).collect();
    let mut m = 1;
    for v in vals{
        let key: u64 = v&0xFFFF;
        let times: u64 = v>>32;
        m *= key;
        println!("Found key {} this many times: {}", key, times);
    }

    return m;
}

fn get_multiplier2(data: &HashMap<u32, u32>) -> u64{
    let mut a:Vec<u64> = data
        .iter()
        .map(|kv| *kv.0 as u64 | (*kv.1 as u64)<<32) 
        .collect();
    a.sort_by(|k1,k2| k1.cmp(k2));
    let vals: Vec<u64> = a.splice(0..3, 0..3).collect();
    let mut m = 1;
    for v in vals{
        let key: u64 = v&0xFFFF;
        let times: u64 = v>>32;
        m *= key;
        println!("Found key {} this many times: {}", key, times);
    }

    return m;
}



fn main() {
    println!("Running AOT day 1!");

    let data = get_data("input1.txt");
    let m = get_multiplier(&data);
    println!("Found result of q1: {}", m);

    let m2 = get_multiplier2(&data);
    println!("Fount resutl to q2: {}", m2);
}
