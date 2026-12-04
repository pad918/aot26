use std::fs::read_to_string;



fn get_input() -> Vec<String>{
    let f = read_to_string("input.txt").expect("NO INPUT FILE!");
    let v: Vec<String> = f.lines().map(|s| s.to_string()).collect();
    return v;
}


fn get_min_instr(barcode: &String) -> u32{
    for l in 1..barcode.len()+1{
        let mut closure: Vec<char>= vec!['?'; l];
        let mut is_legal = true;
        for p in 0..1+barcode.len()/l{
            for i in 0..l{
                if p*l+i >= barcode.len(){
                    break;
                }
                let expected_char = barcode.as_bytes()[p*l+i] as char;
                if closure[i]=='?' {
                    closure[i] = expected_char;
                }
                else if expected_char != '?' && closure[i] != expected_char{
                    is_legal = false;
                    break;
                }
            }
            if !is_legal {
                break;
            }
        }
        if is_legal {
            return l as u32;
        }
    }
    assert!(false, "Found unsolvable pattern");
    return 0;
}


fn solve_q1(barcodes: &Vec<String>) -> u32{
    return barcodes
        .iter()
        .map(
            |c| 
                get_min_instr(c)
            )
        .sum();
}


fn solve_q2(long_bq: &String) -> u32{
    return get_min_instr(long_bq);
}


fn main() {
    println!("AOC day 4!");
    let barcodes = get_input();

    let q1 = solve_q1(&barcodes);
    println!("Q1: {}", q1);

    let long_bq = barcodes.concat();
    let q2 = solve_q2(&long_bq);
    println!("Q2: {}", q2)
}