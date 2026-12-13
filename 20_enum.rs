enum MataKuliah {
    Pemrograman,
    BasisData,
    Jaringan,
    Matematika { sks: u32 },
}

impl MataKuliah {
    fn tampilkan(&self) {
        match self {
            MataKuliah::Pemrograman => println!("Matkul: Pemrograman"),
            MataKuliah::BasisData => println!("Matkul: Basis Data"),
            MataKuliah::Jaringan => println!("Matkul: Jaringan"),
            MataKuliah::Matematika { sks } => {
                println!("Matkul: Matematika, SKS: {}", sks);
            }
        }
    }
}

fn main() {
    let matkul1 = MataKuliah::Pemrograman;
    let matkul2 = MataKuliah::BasisData;
    let matkul3 = MataKuliah::Jaringan;
    let matkul4 = MataKuliah::Matematika { sks: 3 };

    matkul1.tampilkan();
    matkul2.tampilkan();
    matkul3.tampilkan();
    matkul4.tampilkan();
}
