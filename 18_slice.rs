fn main() {
    let kalimat = String::from("Belajar Rust");

    let kata_pertama = &kalimat[..7];
    let kata_kedua = &kalimat[8..];

    println!("Kalimat: {}", kalimat);
    println!("Kata pertama: {}", kata_pertama);
    println!("Kata kedua: {}", kata_kedua);
    println!("Jumlah byte kata kedua: {}", hitung_panjang(kata_kedua));

    let angka = [10, 20, 30, 40, 50];
    let sebagian = &angka[1..4];

    println!("Array lengkap: {:?}", angka);
    println!("Slice array: {:?}", sebagian);
}

fn hitung_panjang(teks: &str) -> usize {
    teks.len()
}
