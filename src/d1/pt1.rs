pub fn calculate_answer(input: String) -> i64 {
    let lists = input
        .split("\n")
        .fold((Vec::new(), Vec::new()), |(list1, list2), x| {
            let x_vec: Vec<i64> = x.split("   ").map(|x| x.parse().unwrap()).collect();

            let mut new_list1 = list1.clone();
            let mut new_list2 = list2.clone();
            new_list1.push(x_vec[0]);
            new_list2.push(x_vec[1]);

            (new_list1, new_list2)
        });
    (0..lists.0.len())
        .fold(
            (0, (lists.0.clone(), lists.1.clone())),
            |(result, lists), _| {
                let min1 = lists.0.clone().into_iter().min().unwrap();
                let min2 = lists.1.clone().into_iter().min().unwrap();

                let mut new_result = result;
                let mut new_lists = lists.clone();

                new_result += (min1 - min2).abs();

                new_lists
                    .0
                    .swap_remove(lists.0.clone().into_iter().position(|x| x == min1).unwrap());
                new_lists
                    .1
                    .swap_remove(lists.1.clone().into_iter().position(|x| x == min2).unwrap());

                (new_result, new_lists)
            },
        )
        .0
}
