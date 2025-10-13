use rand::random_range;
use crate::display_board;

pub fn check(array:Vec<u8>) -> (bool, String) {
    let array_size = array.len() as u8;
    let mut blue_number = 0;
    let mut red_number = 0;
    let mut consecutive_number:u8 = 0;
    let mut previous_number:u8 = 0;
    for item in array {
        if item == 1 {
            red_number += 1;
        }
        else if item == 2 {
            blue_number += 1;
        }
        if red_number > array_size / 2 {
            return (false,"Columns have an equal number of each color".to_string())
        }
        if blue_number > array_size / 2 {
            return (false,"Columns have an equal number of each color".to_string())
        }
        if item == previous_number && item != 0 {
            consecutive_number += 1;
            if consecutive_number > 1 {
                return (false,"Three same color tiles aren't allowed next to each other.".to_string())
            }
        }
        else {
            consecutive_number = 0;
        }
        previous_number = item;
    }
    (true,"".to_string())
}
pub fn check_array(array:Vec<Vec<u8>>) -> (bool,String,u8,bool,bool){
    let mut filled_rows:Vec<Vec<u8>> = Vec::new();
    let mut filled_collums:Vec<Vec<u8>> = Vec::new();
    let collums = get_collums_from_rows(array.to_owned());
    for (index,i) in array.to_owned().iter().enumerate() {
        if !check(i.to_owned()).0 {
            return (false,check(i.to_owned()).1,index as u8,true,false);
        }
        if !i.contains(&0) {
            filled_rows.push(i.to_owned());
        }
    }
    for (index,i) in collums.to_owned().iter().enumerate() {
        if !check(i.to_owned()).0 {
            return (false,check(i.to_owned()).1,index as u8,true,true);
        }
        if !i.contains(&0) {
            filled_collums.push(i.to_owned());
        }
    }


    let mut mut_array = filled_rows.to_owned();
    let mut mut_collums = filled_collums.to_owned();
    mut_array.dedup();
    mut_collums.dedup();
    if filled_rows.len() != mut_array.len() {
        return (false,"Rows have an equal number of each color".to_string(),0,false,false);
    }
    if filled_collums.len() != mut_collums.len() {
        return (false,"Columns have an equal number of each color".to_string(),0,false,false);
    }
    (true,"".to_string(),0,false,false)
}
fn get_collums_from_rows(array:Vec<Vec<u8>>) -> Vec<Vec<u8>>{
    if array.is_empty() {
        return Vec::new();
    }
    let rows = array.len();
    let cols = array[0].len();
    let mut result = vec![Vec::with_capacity(rows); cols];
    for row in array {
        for (col_idx, &value) in row.iter().enumerate() {
            result[col_idx].push(value);
        }
    }
    result
}




pub fn create_row_or_col(size:u8,state:u8) -> Vec<u8>{
    let mut row:Vec<u8> = Vec::with_capacity(size as usize);
    for i in 0..size {
        row.push(state);
    }
    row
}


pub fn row_can_be_solved(row:Vec<u8>) -> bool{
    let mut in_row_count:u8 = 0;
    let mut last_state:u8 = 0;
    let mut red_count:usize = 0;
    let mut blue_count:usize = 0;
    for (ind,i) in row.iter().enumerate() {
        if *i == last_state  && *i != 0{
            in_row_count += 1;
        }
        else {
            in_row_count = 0;
        }
        last_state = *i;
        if row.get((ind as i8 -2) as usize).is_some() {
            if in_row_count == 2 && (row[ind+1]==0 || row[ind-2]==0){
                return true;
            }
        }
        if *i == 1 {
            red_count += 1;
        }
        else if *i == 2 {
            blue_count += 1;
        }
        if red_count == row.len()/2 || blue_count == row.len()/2 {
            return true;
        }
    }
    false
}
pub fn board_can_be_solved(board:Vec<Vec<u8>>) -> bool{
    let board_rows = get_collums_from_rows(board.to_owned());
    for i in board.to_owned() {
        let mut gray_spaces:Vec<usize> = Vec::new();
        if row_can_be_solved(i.to_owned()) && check(i.to_owned()).0{
            return true;
        }


        for (ind,j) in i.iter().enumerate() {
            if *j == 0 {
                gray_spaces.push(ind);
            }
            if gray_spaces.len() == 2 {
                for k in board.clone() {
                    let mut temp_row = k.to_owned();
                    temp_row[gray_spaces[0]] = 0;
                    temp_row[gray_spaces[1]] = 0;
                    if temp_row == i {
                        return true;
                    }
                }
            }
        }

    }
    for i in board_rows {
        let mut gray_spaces:Vec<usize> = Vec::new();
        if row_can_be_solved(i.to_owned()) && check(i.to_owned()).0{
            return true;
        }

        for (ind,j) in i.iter().enumerate() {
            if *j == 0 {
                gray_spaces.push(ind);
            }
            if gray_spaces.len() == 2 {
                for k in board.clone() {
                    let mut temp_row = k.to_owned();
                    temp_row[gray_spaces[0]] = 0;
                    temp_row[gray_spaces[1]] = 0;
                    if temp_row == i {
                        return true;
                    }
                }
            }
        }
    }
    false
}
fn quick_check_board(board:Vec<Vec<u8>>,correct_rows:Vec<Vec<u8>>) -> bool{
    let board_cols = get_collums_from_rows(board.to_owned());
    for i in board {
        if !correct_rows.contains(&i) {
            return false;
        }
    }
    for i in board_cols {
        if !correct_rows.contains(&i) {
            return false;
        }
    }
    true
}
pub fn get_if_complete(board:Vec<Vec<u8>>) -> bool{
    check_array(board.to_owned()).0 && crate::generateboard::board_is_full(board.to_owned())
}
pub fn create_saved_board(size:u8) -> Vec<Vec<u8>> {
    let file = std::fs::read_to_string(format!("{size}x{size}.txt")).unwrap();
    serde_json::from_str::<Vec<Vec<Vec<u8>>>>(&file).unwrap().get(random_range(0..70)).unwrap().to_owned()
}
