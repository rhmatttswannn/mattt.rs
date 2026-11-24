fn main() {
    let mut nama = String::from("Budi");

    let panjang = hitung_panjang(&nama);
    println!("Nama: {}", nama);
    println!("Panjang nama: {} byte", panjang);

    tambah_nama_belakang(&mut nama);
    println!("Setelah diubah: {}", nama);

    let referensi_pertama = &nama;
    let referensi_kedua = &nama;
    println!("Dua referensi baca: {} dan {}", referensi_pertama, referensi_kedua);

    let referensi_mutabel = &mut nama;
    referensi_mutabel.push_str("!");
    println!("Hasil akhir: {}", nama);
}

fn hitung_panjang(teks: &str) -> usize {
    teks.len()
}

fn tambah_nama_belakang(teks: &mut String) {
    teks.push_str(" Santoso");
}