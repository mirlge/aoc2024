pub fn calculate_answer(input: String) -> i64 {
    let lists = input
        .split("\n")
        .fold((Vec::new(), Vec::new()), |(llist, rlist), x| {
            let x_vec: Vec<i64> = x.split("   ").map(|x| x.parse().unwrap()).collect();

            let mut new_llist = llist.clone();
            let mut new_rlist = rlist.clone();
            new_llist.push(x_vec[0]);
            new_rlist.push(x_vec[1]);

            (new_llist, new_rlist)
        });

    lists.0.clone().into_iter().fold(0, |acc, x| {
        let count: i64 = lists
            .1
            .clone()
            .into_iter()
            .filter(|&y| y == x)
            .count()
            .try_into()
            .unwrap();
        acc + x * count
    })
}
