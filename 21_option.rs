fn cari_nilai(nilai: &[i32], indeks: usize) -> Option<i32> {
    nilai.get(indeks).copied()
}

fn main() {
    let nilai = [80, 90, 75];

    for indeks in 0..4 {
        match cari_nilai(&nilai, indeks) {
            Some(angka) => println!("Nilai ke-{}: {}", indeks + 1, angka),
            None => println!("Nilai ke-{} tidak ditemukan", indeks + 1),
        }
    }
}
