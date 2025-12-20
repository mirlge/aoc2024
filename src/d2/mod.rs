pub mod pt1;

pub fn main() {
    let input = std::fs::read_to_string("./inputs/d2.txt").unwrap();

    println!("{}", pt1::calculate_answer(input));
}

#[cfg(test)]
mod tests {
    const EXAMPLE_INPUT: &str = "7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9";

    #[test]
    fn pt1_example_input() {
        assert_eq!(
            crate::d2::pt1::calculate_answer(EXAMPLE_INPUT.to_string()),
            2
        )
    }

    /*
    #[test]
    fn pt2_example_input() {
        assert_eq!(
            crate::d2::pt2::calculate_answer(EXAMPLE_INPUT.to_string()),
            31
        )
    }
    */
}
