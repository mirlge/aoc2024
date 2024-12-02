#[derive(Debug, PartialEq)]
enum Change {
    Increasing,
    Decreasing,
    Undetermined,
}

pub fn calculate_answer(input: String) -> i64 {
    let input_vec: Vec<Vec<i64>> = input
        .split("\n")
        .map(|x| -> Vec<i64> { x.split(" ").map(|y| y.parse().unwrap()).collect() })
        .collect();
    input_vec.clone().into_iter().fold(0, |acc, x| {
        if x.clone()
            .into_iter()
            .enumerate()
            .fold(
                (true, Change::Undetermined, x[0]),
                |(safe, change, last), (i, y)| {
                    if i == 0 || !safe {
                        return (safe, change, last);
                    }

                    if last == y
                        || (last - y).abs() > 3
                        || (y < last && change == Change::Increasing)
                        || (y > last && change == Change::Decreasing)
                    {
                        return (false, change, y);
                    }

                    if y < last {
                        return (safe, Change::Decreasing, y);
                    }
                    if y > last {
                        return (safe, Change::Increasing, y);
                    }

                    panic!("Unexpected");
                },
            )
            .0
        {
            return acc + 1;
        }
        acc
    })
}
