#[derive(Debug)]
enum Change {
    Increasing,
    Decreasing,
    Undetermined,
}

pub fn calculate_answer(input: String) -> i64 {
    let input_vec: Vec<Vec<i64>> = input
        .split("\n")
        .map(|x| -> Vec<i64> { x.split("\n").map(|y| y.parse().unwrap()).collect() })
        .collect();
    input_vec.clone().into_iter().fold(0, |acc, x| {
        if x.clone()
            .into_iter()
            .fold(
                (true, Change::Undetermined, x[0]),
                |(safe, change, last), y| (safe, change, last),
            )
            .0
        {
            return acc + 1;
        }
        acc
    })
}
