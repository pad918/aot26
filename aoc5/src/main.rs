use std::{collections::{HashMap, HashSet}, fs::read_to_string};

#[derive(Copy, Clone)]
enum OType {
    APPEND,
    MUL,
    DIV,
    REPLACE,
    OCT,
    BKSP
}

#[derive(Copy, Clone)]
struct Operation{
    o_type:  OType,
    o_value1: i32,
    o_value2: i32
}

#[derive(Copy, Clone)]
struct OpState{
    s: i32,
    d: u32,
    o: Operation,
}

fn parse_button(btn: String) -> Operation{
    let mid_text = &btn[1..btn.len()-1];

    if mid_text == "oct" {
        return Operation { o_type: OType::OCT, o_value1: 0, o_value2: 0 };
    }

    if mid_text == "bksp" {
        return Operation { o_type: OType::BKSP, o_value1: 0, o_value2: 0 };
    }

    if mid_text.contains("*"){
        return Operation { 
            o_type: OType::MUL, 
            o_value1: i32::from_str_radix(
                &mid_text[1..mid_text.len()], 10)
                    .expect("Parse error"),
            o_value2: 0
        };
    }

    if mid_text.contains("/"){
        return Operation { 
            o_type: OType::DIV, 
            o_value1: i32::from_str_radix(
                &mid_text[1..mid_text.len()], 10)
                    .expect("Parse error"),
            o_value2: 0
        };
    }

    if mid_text.contains("->"){
        let ns: Vec<&str> = mid_text.split("->").collect();
        assert_eq!(ns.len(), 2, "NOT TWO ->");
        let n0 = i32::from_str_radix(ns[0],10).expect("Parse int 1 error");
        let n1 = i32::from_str_radix(ns[1],10).expect("Parse int 2 error");
        return Operation { 
            o_type: OType::REPLACE, 
            o_value1: n0,
            o_value2: n1
        };
    }

    return Operation { 
        o_type: OType::APPEND, 
        o_value1: i32::from_str_radix(mid_text,10).expect("Parse append int"), 
        o_value2: 0 
    }
}

fn get_possible_buttons() -> Vec<Operation>{
    let f_text = read_to_string("input.txt").expect("NO INPUT FILE!");
    let parts = f_text.split(" ");
    
    return parts.map(
        |b_t|
        parse_button(b_t.to_string())
    ).collect();
}

fn replace_digits(val: i32, source: i32, dest: i32) -> i32{
    return i32::from_str_radix(
        format!("{}", val)
            .replace(
                source.to_string().as_str(), 
                dest.to_string().as_str()).as_str(), 
                10)
            .expect("PARSE ERROR, REPLACE");
}


fn perform_button(s: i32, btn: Operation) -> i32{
    let nv = match btn.o_type {
            OType::MUL => s*btn.o_value1,
            OType::DIV => s/btn.o_value1,
            OType::APPEND => s*10 + btn.o_value1,
            OType::OCT => i32::from_str_radix(format!("{:o}", s).as_str(), 10).expect("OCT ERR"),
            OType::BKSP => s/10,
            OType::REPLACE => replace_digits(s, btn.o_value1, btn.o_value2),
        };
    return nv;
}


// Use max_depth = u32::MAX for no limit on depth!
fn get_reachable_values(possible_btns: &Vec<Operation>, max_depth: u32) -> HashSet<u32>{
    // Key = reached number, value = highest depth the number was observed!
    let mut cache: HashMap<u32, u32> = HashMap::new();
    let mut queue: Vec<OpState> = vec![];
    queue.append(&mut possible_btns.iter().map(
            |b|
            OpState{
                s: 0,
                d: 1,
                o: b.clone(),
            }
        ).collect()
    );

    while !queue.is_empty() {
        let state = queue.pop().expect("Invalid queue state");
        let nv = perform_button( state.s, state.o);
        if nv >= 10000 || cache.contains_key(&(nv as u32)) && (max_depth==u32::MAX || cache[&(nv as u32)]<=state.d) {
            continue;
        }
        cache.insert(nv as u32, state.d);
        if state.d < max_depth {
            queue.append(
                &mut possible_btns.iter().map(
                    |b|
                    OpState{
                        s: nv,
                        d: state.d+1,
                        o: b.clone(),
                    }
                ).collect()
            );
        }
    }
    let r: HashSet<u32> = cache.keys().map(|v| *v).collect();
    return r;

}

fn solve_q1(btns: &Vec<Operation>) -> u32 {
    let reached = get_reachable_values(btns, 3);
    return reached.iter().sum();
}


fn solve_q2(btns: &Vec<Operation>) -> u32 {
    let reached = get_reachable_values(btns, u32::MAX);
    return reached.iter().sum();
}

fn main() {
    println!("Running AOC day 5");
    let btns = get_possible_buttons();
    println!("WE HAVE: {} buttons, giving total {} combinations", btns.len(), 3_i32.pow(btns.len() as u32));
    let q1 = solve_q1(&btns);
    println!("Result of q1: {}", q1);
    let q2 = solve_q2(&btns);
    println!("Result of q2: {}", q2);
}
