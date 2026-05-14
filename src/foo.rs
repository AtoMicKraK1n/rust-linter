fn main() {
    let x = Ok::<&str, ()>("a").unwrap();
    let y = Some(12);
    let y = y.unwrap();
}