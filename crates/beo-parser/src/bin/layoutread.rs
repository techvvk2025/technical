fn main() {
    let path = std::env::args().nth(1).expect("dùng: layoutread <layout.pdf>");
    let r = beo_parser::drawing::read_layout(&std::fs::read(path).unwrap()).unwrap();
    println!("{r:#?}");
}
