fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // 2 berarti berisi arg0 dan target
    if args.len() <= 2 {
        eprintln!("Usage: ./nama_program <arg0> <arg1> ... <arg(N-1)> <argN / target>");
        std::process::exit(1);
    }

    let mut vector: Vec<u128> = Vec::new();
    for arg in args {
        let num: u128 = arg.parse().expect("args harus angka");
        vector.push(num);
    }

    // sliding dari i (kiri) ke j (kanan)
    let (mut i, mut j) = (0, 0);
    let mut smallest_subvector_length = usize::MAX;

    // arg terakhir = target
    while i < vector.len() - 1 && j < vector.len() - 1 {
        // sv = sub_vector
        let sv = &vector[i..=j];
        let sv_sum = sv.iter().sum::<u128>();
        let sv_length = sv.len();

        if sv_sum == *vector.last().unwrap() && sv_length < smallest_subvector_length {
            smallest_subvector_length = sv_length;
            j = j + 1;
        } else if sv_sum < *vector.last().unwrap() {
            j = j + 1;
        } else if sv_sum > *vector.last().unwrap() {
            i = i + 1;
        }
    }

    let res = if smallest_subvector_length == usize::MAX {
        0
    } else {
        smallest_subvector_length
    };
    println!("{}", res)
}
