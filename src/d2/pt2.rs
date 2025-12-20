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
                (0, Change::Undetermined, x[0]),
                |(safe, change, last), (i, y)| {
                    if i == 0 || safe > 1 {
                        return (safe, change, last);
                    }

                    if last == y
                        || (last - y).abs() > 3
                        || (y < last && change == Change::Increasing)
                        || (y > last && change == Change::Decreasing)
                    {
                        if i + 1 < x.len()
                            && (last == x[i + 1]
                                || (last - x[i + 1]).abs() > 3
                                || (x[i + 1] < last && change == Change::Increasing)
                                || (x[i + 1] > last && change == Change::Decreasing))
                        {
                            return (2, change, y);
                        }

                        return (safe + 1, change, y);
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
            <= 1
        {
            return acc + 1;
        }
        acc
    })
}
