fn main() {
let args: Vec<String> = std::env::args().skip(1).collect();
    // 2 berarti berisi arg0 dan target
    if args.len() <= 2 {
        eprintln!("Usage: ./nama_program <arg0> <arg1> ... <arg(N-1)> <argN / target>");
        std::process::exit(1);
    }
}
