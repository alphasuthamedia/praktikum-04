fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // 2 berarti berisi program itu sendiri + elemen 0 array
    if args.len() <= 3 {
        eprintln!("Usage: ./nama_program <arg0> <arg1> ... <arg(N-1)> <argN / target>");
        std::process::exit(1);
    }

    let mut vector: Vec<i128> = Vec::new();
    for arg in args {
        let num: i128 = arg.parse().expect("args harus angka");
        vector.push(num);
    }

    let mut max_diff = 0;
    let (mut i, mut j) = (0, 1);

    while i < vector.len() {
        let diff = vector[i..=j].last().unwrap() - vector[i..=j].first().unwrap();
        if diff >= max_diff {
            max_diff = diff;
            j += 1
        } else if diff < max_diff {
            i += 1;
        }
    }

    println!("{}", max_diff)
}
