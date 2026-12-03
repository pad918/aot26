use std::{collections::{HashSet}, fs::read_to_string};

fn get_data(file_name: &str) -> HashSet<(i32, i32)>{
    let file_str = read_to_string(file_name).expect("No such file");
    let rows:Vec<&str> = file_str.lines().map(|l| l).collect();
    /* 
        Higher order functions make the code easy to read
            /s
    */
    let hs = HashSet::from_iter(
        rows.iter()
            .zip(0..rows.len())
            .map(
                |(row, r)| 
                row
                    .chars()
                    .zip(0..row.len())
                    .filter_map(
                        |(value, c)| 
                            match value {
                                '#' => Some((r as i32, c as i32)),
                                _ => None
                            }
                    ).collect::<Vec<(i32, i32)>>()
            )
            .flatten()
            .collect::<Vec<(i32, i32)>>()
    );

    return hs;
}

fn rot_tuple(tup:(i32, i32)) -> (i32, i32){
    return (-tup.1, tup.0);
}

fn count_squares(data: &HashSet<(i32, i32)>, allow_rotated: bool) -> i32{
    let mut square_corners = 0;
    
    for p0 in data{
        for p1 in data{
            if p0 == p1 {continue;}
            let o1 = (p1.0-p0.0, p1.1-p0.1);
            let o2 = rot_tuple(o1);
            let o3 = rot_tuple(o2);
            let p2 = (o2.0+p1.0, o2.1+p1.1);
            let p3 = (o3.0+p2.0, o3.1+p2.1);

            if data.contains(&p2) && data.contains(&p3) && (
                allow_rotated || o1.0==0 || o1.1==0) {
                square_corners += 1;
            }

        }
    }
    assert_eq!(square_corners&3, 0, "Each square should be counted 4 times!");
    return square_corners/4;
}

fn main() {
    println!("Running AOT day 3");
    let data = get_data("input.txt");
    let m = count_squares(&data, false);
    println!("Found result of q1: {}", m);
    let m2 = count_squares(&data, true);
    println!("Found result of q2: {}", m2);
}
