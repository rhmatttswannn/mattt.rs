struct Mahasiswa {
    nama: String,
    umur: u32,
    aktif: bool,
}

impl Mahasiswa {
    fn tampilkan(&self) {
        println!("Nama: {}", self.nama);
        println!("Umur: {}", self.umur);
        println!("Aktif: {}", self.aktif);
    }

    fn tambah_umur(&mut self) {
        self.umur += 1;
    }
}

fn main() {
    let mut mahasiswa = Mahasiswa {
        nama: String::from("Budi"),
        umur: 20,
        aktif: true,
    };

    mahasiswa.tampilkan();

    mahasiswa.tambah_umur();
    println!("Setelah bertambah umur:");
    mahasiswa.tampilkan();
}
