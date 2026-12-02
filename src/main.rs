use std::io;
use rand::Rng;
fn main() {
    let angka_rahasia: i32 = rand::thread_rng().gen_range(1..=100);
    loop {
        
    println!("tebak angkanya!");
    println!("ketik tebakanmu");
    let mut tebakan = String::new();


io::stdin()
.read_line(&mut tebakan)
.expect("gagal membaca input");

let tebakan: i32 = tebakan.trim().parse().expect("Masukkan angka!");

println!("tebakanmu : {}",tebakan);
if tebakan < angka_rahasia {
    println!("kekecilan!");
} else if tebakan > angka_rahasia {
    println!("kegedean!");
} else {
    println!("benar!");
    break;
}
}
}

