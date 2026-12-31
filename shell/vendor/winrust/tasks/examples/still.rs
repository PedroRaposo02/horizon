fn main() {
    let a: Vec<String> = std::env::args().skip(2).collect();
    winrust_tasks::run(std::env::args().nth(1).unwrap().into(), &a);
}
