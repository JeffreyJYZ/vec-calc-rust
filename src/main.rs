use itertools::Itertools;
use std::io::{Error, stdin};

fn main() -> Result<(), Error> {
    println!("Please enter the array (comma separated)");
    let mut arr_input = String::new();
    match stdin().read_line(&mut arr_input) {
        Err(e) => {
            println!("Failed to read input {}", e.to_string());
            return Err(e);
        }
        _ => {}
    };
    let arr: Vec<i32> = arr_input
        .split(",")
        .filter_map(|s| s.trim().parse::<i32>().ok())
        .collect();

    let mut sums: Vec<i32> = vec![];

    println!("\nYou entered:\n{}", arr_input);
    println!("The array is:\n{:?}\n", arr);
    let total_sum: i32 = arr.iter().sum();
    for (i, item) in arr.iter().enumerate() {
        sums.push(*item + if i == 0 { 0 } else { sums[i - 1] });
    }
    println!("The sum of the array is: {}", total_sum);
    println!(
        "The sums of each element with the previous one are: {:?}",
        sums
    );
    println!("{}", sums.iter().join(" "));
    println!("{}", sums.iter().join(","));
    println!("{}", sums.iter().join(", "));
    Ok(())
}
