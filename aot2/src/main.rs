use std::{collections::HashMap, fs::read_to_string};



fn get_data(file_name: &str) -> Vec<i32>{
    let translation = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    let file_str = read_to_string(file_name).expect("No such file");
    let program: Vec<i32> = file_str
        .chars()
        .map(|c| *translation.get(&c).expect("INVALID CHAR IN PROGRAM"))
        .collect();
    return program;
}

fn get_answer1(program: &Vec<i32>) -> i32{
    let mut m: i32 = 0;
    let mut i: i32 = 0;
    for p in program{
        let step_size = match *p > i {
            true => p-i,
            false => if *p!=i {6-(i-p)} else {6},
        };
        m += step_size;
        i = *p;
    }
    return m;
}

fn reorder_for_q2(program: &mut Vec<i32>){
    let order = HashMap::from([
        (0, 0),
        (1, 5),
        (2, 4),
        (3, 3),
        (4, 2),
        (5, 1),
    ]);

    program.sort_by(|a, b| 
        order
            .get(a)
            .expect("Invalid num")
            .cmp(
                order
                    .get(b)
                    .expect("Invalid num")
                )
            );
}


fn main() {
    println!("Running AOT day 2");

    let mut data = get_data("input.txt");
    let m = get_answer1(&data);
    println!("Found result of q1: {}", m);

    reorder_for_q2(&mut data);
    let m2 = get_answer1(&data);
    println!("Found result of q2: {}", m2);

}
