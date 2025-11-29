fn main() {
    let mut res = 42;
    let option = Some(12);
    // TODO: Fix the Clippy lint.
    res = match option {
        Some(n) => res + n,
        None => res,
    };

    println!("{res}");
}
