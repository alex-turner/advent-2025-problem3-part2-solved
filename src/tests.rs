////////////////////////TESTS//////////////////

use super::*;


#[test]
fn test_find_leftmost_highest_left_side_number() {
    // let number_str = "4522445145543645454343253542221455532354534564325445322522535254222337733425252243221532745237255133";
    let number_str = "6252536321432743472244167342323675732726575412571775613245775732227775657226312524123527567671676189";

    let expected = '7';
    let left_offset_index = 0;
    let right_offset_size = 11;
    assert_eq!(expected, 
        find_leftmost_highest_left_side_number(number_str, left_offset_index, right_offset_size).unwrap().1);
    // assert_eq!(expected, find_leftmost_highest_left_side_number(number_str, left_offset_index, right_offset_size).1);
}
    // is there a reg ex for this.  

#[test]
fn test_find_highest_right_side_number() {
    let number_str = "6252536321432743472244167342323675732726575412571775613245775732227775657226312524123527567671676189";
    let expected = '9';
    let left_offset_index = 0;
    let right_offset_size = 11;

    let highest_left_side_number = find_leftmost_highest_left_side_number(number_str, left_offset_index, right_offset_size);
    assert_eq!(expected, find_highest_right_side_number(number_str,highest_left_side_number.unwrap().0));
}

// #[test]
// fn test_find_highest_number() {
//     let number_str = "6252536321432743472244167342323675732726575412571775613245775732227775657226312524123527567671676189";
//     let expected = 89;
//     assert_eq!(Some(expected), find_highest_number(number_str));
// }

#[test]
fn test_enumerate() {
    // let digit_string = "12345";
    let digit_string = "6252536321432743472244167342323675732726575412571775613245775732227775657226312524123527567671676189";


    println!("string length {}", digit_string.len());

    for (index, digit) in digit_string.chars().enumerate() {
        if index < digit_string.len() {

            println!("Index: {}, Digit: {}", index, digit);
        }
        println!("No if: Index: {}, Digit: {}", index, digit);

    }
}

#[derive(Copy)]
#[derive(Clone)]
#[derive(Debug)]
#[derive(PartialOrd)]
#[derive(PartialEq)]
#[derive(Ord)]
#[derive(Eq)]
struct Hit {
    index: usize,
    digit: char,
}

impl Hit {
    fn new(index: usize, digit: char ) -> Self {
        Self { index, digit }   
    }
}

#[test]
fn test_arrays_and_vectors() {
    let mut twelve_tuples: [Hit; 12] = [Hit::new(0, '0');12];
    // println!("{:?}", twelve_tuples);
    twelve_tuples[2] = Hit::new(6,'7');
    twelve_tuples[0] = Hit::new(4,'8');
    println!("{:#?}\n", twelve_tuples);
    twelve_tuples.sort();

    println!("{:#?}", twelve_tuples);
        for i in (1..=9).rev() {
        println!("{}", i);
    }

}

#[test]
fn test_find_highest_12_digits() {

    let mut twelve_tuples: [Hit; 12] = [Hit::new(0, '0');12];
    let digit_string = "6252536321432743472244167342323675732726575412571775613245775732227775657226312524123527567671676189";    
    // need to count down from 9s.  Get all 9s, get all 8s, until there are 12 digits, keep indexes, sort by indexes.  
    // won't run out before 12 are found due to nature of the 1-9 set over 100 digits.
    let result = find_highest_12_digits (digit_string);
    let expected = 123456789789u64;
    assert_eq!(result,expected);

    
}

#[test]
fn test_find_tuples_by_number() {
    let digit_string = "6252536321432743472244167342323675732726575412571775613245775732227775657226312524123527567671676189";    

    
    let test_num = '9';
    let expected = vec![(99,'9')];
    let result = find_tuples_by_number(test_num, digit_string);
    assert_eq!(expected,result);

}

#[test]
fn test_chars_into_u64() {
    let char_vec: Vec<char> = vec!['1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '1', '2'];
    
    // 1. Convert Vec<char> to String
    let s: String = char_vec.into_iter().collect();
    
    // 2. Parse String into u64
    let result: u64 = s.parse().expect("Not a valid number");
    
    println!("{}", result); // Outputs: 123456789012
}

#[test]
fn test_find_highest_voltage_in_a_line() {
    // it's not enough to skim off the highest numbers, work your way down, and sort.
    // it has to be the highest possible voltage extracted from the line, and that means
    // higher numbers on the right carry more weight, even though the numbers still have to 
    // be in the order given.  That is, 2831129 might be higher than 2199999.
    /* 
    So, how to find that number?  Will have to find highest rightmost, then highest after that, until 12 found. 
    that's not enough though, maybe. Might need those functions back, also, from part one.

    E.g. if line ends with 119999 finding highest rightmost won't get the number as numbers to its left will be 
    needed. need to find highest rightmost that is 12 or more from the end.  and then 11 or more, etc.

    that too has an edge condition though perhaps, if the numbers run out -- maybe.
     */

    /* OK thought through the algorithm on paper.  Not at all sure of implementation but gist is you need
    the rightmost highest number while not considering the last 11 digits, then in next pass last highest
    plus one to all but last 10 digits, etc, breaking if next highest is at end of permitted range since after
    that it has to be all in order anyway. Need a bunch of cursors to track that.  may need while loop also 
    with max of 12 iterations.  Does rust use iters for while loops?  
    
    probably want "while let" with iterator see https://doc.rust-lang.org/reference/expressions/loop-expr.html */
    let digit_string = "6252536321432743472244167342323675732726575412571775613245775732227775657226312524123527567671676189";    
    println!("last 12: {}", &digit_string[88..]);
    let expected = 777777777789;
    assert_eq!(expected,find_highest_voltage_in_a_line(digit_string));

    let digit_string = "1622233224223242225223226253345331335142347122554523313243535325924223222222332241922222221423233121";    
    println!("last 12: {}", &digit_string[88..]);
    let expected = 992423233121;
    assert_eq!(expected,find_highest_voltage_in_a_line(digit_string));


}

#[test]

fn test_find_highest_voltage_in_a_line_vs_advent_examples () {
    let digit_string = "987654321111111";    
    println!("last 12: {}", &digit_string[3..]);
    let expected = 987654321111;
    assert_eq!(expected,find_highest_voltage_in_a_line(digit_string));

    let digit_string = "811111111111119";    
    println!("last 12: {}", &digit_string[3..]);
    let expected = 811111111119;
    assert_eq!(expected,find_highest_voltage_in_a_line(digit_string));

    let digit_string = "234234234234278";    
    println!("last 12: {}", &digit_string[3..]);
    let expected = 434234234278;
    assert_eq!(expected,find_highest_voltage_in_a_line(digit_string));

    let digit_string = "818181911112111";    
    println!("last 12: {}", &digit_string[3..]);
    let expected = 888911112111;
    assert_eq!(expected,find_highest_voltage_in_a_line(digit_string));
}

#[test]

fn test_find_highest_voltage_in_a_line_vs_advent_example_that_broke () {

    let digit_string = "234234234234278";    
    println!("last 12: {}", &digit_string[3..]);
    let expected = 434234234278;
    assert_eq!(expected,find_highest_voltage_in_a_line(digit_string));
    // got 4234234234278 -- 13 chars.  second char 2 is wrong.

    // problem is in test for shortcut branch. yup. in that case.

}
