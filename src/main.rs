use std::{fs, io};

fn main() {
    let filename = "input_joltage.txt";
    let mut total_joltage = 0;
    match read_lines_as_strings(filename) {
        Ok(lines) => {
            for line in lines.iter() {
                println!("line: {}", line);

                total_joltage += find_highest_voltage_in_a_line(line);
                println!("total joltage subtotal: {}",&total_joltage);
            }

        }
        Err(e) => {
            eprintln!("Error reading file: {}", e);
        }
    }
    println!("TOTAL JOLTAGE: {}", total_joltage);
}

fn read_lines_as_strings(filename: &str) -> io::Result<Vec<String>> {
    let contents = fs::read_to_string(filename)?;
    let lines: Vec<String> = contents
        .lines()
        .map(String::from) // Convert &str slices returned by .lines() to owned Strings
        .collect();
    Ok(lines)
}

fn find_leftmost_highest_left_side_number (line: &str, left_offset_index: usize, right_offset_size: usize) -> io::Result<(usize, char)> {
    let mut highest = '0';
    let mut index_of_highest = 0;
    let subline:&str = &line[left_offset_index..];
    // let (index, mut highest) = result;
    let iter = subline.chars().enumerate();
    // iter.size_hint()
    let line_length = subline.len();
    println!("subline length: {}",line_length);
    for (index, digit) in iter {
        if index < (subline.len() - right_offset_size) { //can't include last char yet re numbers like 89
            if digit > highest { // replace only if number is higher so will show index of first one which is what we want
                highest = digit;
                index_of_highest = index;
                // result = i;
            }
        } else {
            break;
        }
    }
    
    Ok((index_of_highest,highest))

}


fn find_highest_right_side_number (line: &str, index_of_highest_left_side_number: usize) -> char {
    let mut highest = '0';
    let right_side_line = &line[index_of_highest_left_side_number + 1..];
    // let (index, mut highest) = result;
    for (index,digit) in right_side_line.chars().enumerate() {
        if index < right_side_line.len() { //can't include last char yet re numbers like 89
            if digit > highest {
                highest = digit;
            }

        }
    }
    
    highest

}


fn chars_into_u64(char_vec:Vec<char>) -> u64 {
    
    // 1. Convert Vec<char> to String
    let s: String = char_vec.into_iter().collect();
    
    // 2. Parse String into u64
    let result: u64 = s.parse().expect("Not a valid number");
    
    println!("{}", result); // Outputs: 123456789012
    result
}

// #[derive(Copy)]
// #[derive(Clone)]
// #[derive(Debug)]
// #[derive(PartialOrd)]
// #[derive(PartialEq)]
// #[derive(Ord)]
// #[derive(Eq)]
// struct Hit {
//     index: usize,
//     digit: char,
// }

// impl Hit {
//     fn new(index: usize, digit: char ) -> Self {
//         Self { index, digit }   
//     }
// }

fn find_highest_12_digits (line:&str) -> u64 {

    // need to count down from 9s.  Get all 9s, get all 8s, until there are 12 digits, keep indexes, sort by indexes.  
    // won't run out before 12 are found due to nature of the 1-9 set over 100 digits.
    // let mut countdown = 9;
    // let mut twelve_tuples: [Hit; 12] = [Hit::new(0, '0');12];

    // let (index,digit) = find_highest_left_side_number (line);
    // let highest_right_side_number = find_highest_right_side_number (line, index);
    let mut nums: Vec<(usize, char)> = Vec::new();
    let mut char_result:Vec<char> = Vec::new();
    let iter = ['9','8','7','6','5','4','3','2','1'].iter();

    for i in iter {
    // for i in (1u8..10).rev() {
    // for i in (1..10).rev() {
        // let countdown = char::from_u32(*i)?;
        // println!("countdown: {:?}, i: {}", countdown,i);
        // let char_num = *i as char;
        // println!("char_num: {}, i: {}", char_num, i);
        // println!("i in find_highest_12: {}", *i);


        nums.append(&mut find_tuples_by_number(*i,line));
        if nums.len() >= 12 {

            println!("nums raw: {:?}", nums);
            nums.truncate(12);
            println!("nums truncated: {:?}", nums);
            nums.sort();
            println!("nums sorted: {:?}", nums);

            

            for i in nums.iter() {
                char_result.push(i.1);

            }
            println!("char_result: {:?}", &char_result);
            break;
        }
        println!("nums: {:?}", nums)
    }
    chars_into_u64(char_result)
    // chars_to_u64(char_result)
    // Some(234)

}

// maybe inline this as cursor?
fn find_tuples_by_number(countdown:char, line: &str) -> Vec<(usize, char)> {

    let iter = line.chars().enumerate();
    let mut result: Vec<(usize, char)> = Vec::new();
    // let num_char = char::from_u32(num).expect("None");
    for (index, digit_in_line) in iter {
        // if 'a' == 'a' {
        // println!("digit_in_line: {} countdown: {}", digit_in_line, countdown);
        // let are_they_equal = digit_in_line == countdown;
        // println!("digit_in_line == countdown: {}", are_they_equal);
        if digit_in_line == countdown {
            result.push((index,countdown));           
        }
    }

    result
}

fn find_highest_voltage_in_a_line(line:&str) -> u64 {

    /*
    So, again, first find the highest digit not including the last 11.  
    If it's the last 12th, the rest are the final answer.  If not, record
    value and index.  In next iteration, start from one plus that index and
    search to one plus right side offest.
    repeat.  can break whenever leftmost highest is index of offset. shouldn't
    be too hard. plane is landing soon. hope P is OK.
     */

    let mut result_vec: Vec<char> = Vec::new();
    let mut left_offset_index = 0;
    let mut right_offset_size = 12; 

    while result_vec.len() < 12 {
        
        match find_leftmost_highest_left_side_number (line, left_offset_index, right_offset_size - 1) {
            Ok((index_of_highest_left_side_number, highest_left_digit)) => {
                println!("leftmost highest index: {}, digit: {}", index_of_highest_left_side_number, highest_left_digit);
                if index_of_highest_left_side_number == line.len() - (right_offset_size) {
                    let subline:&str = &line[index_of_highest_left_side_number..];
                    result_vec.append(&mut subline.chars().collect()); // return since this is going to be highest
                } else {
                    left_offset_index = left_offset_index + index_of_highest_left_side_number + 1;
                    println!("left offset index: {}", left_offset_index);
                    right_offset_size = right_offset_size - 1;
                    println!("right offset size: {}", right_offset_size);
                    result_vec.push(highest_left_digit);
                }
            },
            Err (e) => {
                eprintln!("Error reading line: {}", e);
            }
        };
    }
println!("result vec length: {}", result_vec.len());

if result_vec.len() != 12 {
   panic!("result_vec length wrong: {} for {}", result_vec.len(), line)
} 

// panic!()

chars_into_u64(result_vec)


    // 444

}


#[cfg(test)]    
mod tests;
