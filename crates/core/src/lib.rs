//! Hitungan dividen investor.
//!
//! Semua nilai uang disimpan sebagai bilangan bulat rupiah (`i64`), jadi
//! tidak ada selisih akibat pembulatan pecahan. Nama dan angkanya tidak ada
//! di kode ini: `build.rs` memasukkannya dari data privat saat build.

pub mod format;

include!(concat!(env!("OUT_DIR"), "/data.rs"));

struct DataInvestor {
    nama: &'static str,
    keterangan: Option<&'static str>,
    saham_permil: i64,
    modal_dihitung: bool,
    catatan: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bulan {
    pub tahun: u16,
    pub bulan: u8,
}

impl Bulan {
    const NAMA: [&str; 12] = [
        "Januari",
        "Februari",
        "Maret",
        "April",
        "Mei",
        "Juni",
        "Juli",
        "Agustus",
        "September",
        "Oktober",
        "November",
        "Desember",
    ];
    const SINGKAT: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
    ];

    pub fn nama(self) -> &'static str {
        Self::NAMA[self.bulan as usize - 1]
    }

    pub fn singkat(self) -> &'static str {
        Self::SINGKAT[self.bulan as usize - 1]
    }

    /// Contoh: `November 2026`.
    pub fn panjang(self) -> String {
        format!("{} {}", self.nama(), self.tahun)
    }

    /// Contoh: `Nov 2026`.
    pub fn pendek(self) -> String {
        format!("{} {}", self.singkat(), self.tahun)
    }
}

/// Pemegang saham, menurut urutan di data. Yang pertama adalah grup yang
/// dividennya dibagi lagi ke anggota.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Investor {
    Grup,
    Kedua,
    Ketiga,
}

impl Investor {
    pub const SEMUA: [Self; 3] = [Self::Grup, Self::Kedua, Self::Ketiga];

    fn data(self) -> &'static DataInvestor {
        &INVESTOR[self as usize]
    }

    pub fn nama(self) -> &'static str {
        self.data().nama
    }

    /// Teks di belakang nama, misalnya anggota grupnya.
    pub fn keterangan(self) -> Option<&'static str> {
        self.data().keterangan
    }

    pub fn catatan(self) -> Option<&'static str> {
        self.data().catatan
    }

    /// Saham dalam per seribu, supaya setengah persen tetap bilangan bulat.
    pub fn saham_permil(self) -> i64 {
        self.data().saham_permil
    }

    /// Modal menurut saham x RAB.
    pub fn modal(self) -> i64 {
        RAB * self.saham_permil() / 1000
    }

    /// Benar bila modalnya hanya hasil perhitungan, bukan rincian setoran.
    pub fn modal_dihitung(self) -> bool {
        self.data().modal_dihitung
    }

    pub fn dividen_tetap(self) -> i64 {
        DIVIDEN_TETAP[self as usize]
    }
}

/// Anggota grup, menurut urutan di data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Anggota(usize);

impl Anggota {
    pub const SEMUA: [Self; JUMLAH_ANGGOTA] = {
        let mut semua = [Self(0); JUMLAH_ANGGOTA];
        let mut i = 0;
        while i < JUMLAH_ANGGOTA {
            semua[i] = Self(i);
            i += 1;
        }
        semua
    };

    pub fn nama(self) -> &'static str {
        ANGGOTA[self.0].0
    }

    pub fn modal(self) -> i64 {
        ANGGOTA[self.0].1
    }
}

/// Modal seluruh grup.
pub fn modal_grup() -> i64 {
    Investor::Grup.modal()
}

/// Hal yang perlu dicek di laporan bulan tertentu.
pub struct Catatan {
    pub tahun: u16,
    pub bulan: &'static [u8],
    pub isi: &'static str,
}

impl Catatan {
    pub fn judul(&self) -> String {
        let nama: Vec<_> = self
            .bulan
            .iter()
            .map(|b| {
                Bulan {
                    tahun: self.tahun,
                    bulan: *b,
                }
                .nama()
            })
            .collect();
        format!("{} {}", nama.join(" dan "), self.tahun)
    }
}

pub fn catatan() -> &'static [Catatan] {
    CATATAN
}

pub fn catatan_bulan(b: Bulan) -> impl Iterator<Item = &'static Catatan> {
    CATATAN
        .iter()
        .filter(move |c| c.tahun == b.tahun && c.bulan.contains(&b.bulan))
}

/// Satu laporan bulanan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Laporan {
    pub bulan: Bulan,
    pub pendapatan: i64,
    pub total_pendapatan: i64,
    pub hpp: i64,
    pub biaya: i64,
    pub noi: i64,
    pub manager_fee: i64,
    dividen: [i64; 3],
}

impl Laporan {
    pub fn bagi_hasil(&self) -> bool {
        self.bulan >= MULAI_BAGI_HASIL
    }

    pub fn laba_setelah_fee(&self) -> i64 {
        self.noi - self.manager_fee
    }

    pub fn dividen(&self, siapa: Investor) -> i64 {
        self.dividen[siapa as usize]
    }

    pub fn total_dividen(&self) -> i64 {
        self.dividen.iter().sum()
    }

    /// Laba yang tersisa setelah dividen. Nol pada masa bagi hasil, selain
    /// selisih pembulatan satu rupiah di laporan.
    pub fn sisa(&self) -> i64 {
        self.laba_setelah_fee() - self.total_dividen()
    }
}

/// Seluruh laporan, dari yang paling lama.
pub fn laporan() -> &'static [Laporan] {
    &LAPORAN
}

pub fn bulan_pertama() -> Bulan {
    laporan()[0].bulan
}

pub fn bulan_terakhir() -> Bulan {
    laporan()[laporan().len() - 1].bulan
}

pub fn total(siapa: Investor) -> i64 {
    laporan().iter().map(|l| l.dividen(siapa)).sum()
}

pub fn total_semua() -> i64 {
    laporan().iter().map(Laporan::total_dividen).sum()
}

/// Membagi `jumlah` ke tiap anggota menurut modal. Rupiah sisa pembulatan
/// diberikan ke pecahan terbesar, jadi hasilnya selalu berjumlah tepat.
pub fn bagi_grup(jumlah: i64) -> [i64; JUMLAH_ANGGOTA] {
    let mut hasil = [0i64; JUMLAH_ANGGOTA];
    let mut pecahan = [(0i64, 0usize); JUMLAH_ANGGOTA];
    for (i, a) in Anggota::SEMUA.iter().enumerate() {
        let kali = i128::from(jumlah) * i128::from(a.modal());
        let modal = i128::from(modal_grup());
        hasil[i] = kali.div_euclid(modal) as i64;
        pecahan[i] = (kali.rem_euclid(modal) as i64, i);
    }
    let sisa = (jumlah - hasil.iter().sum::<i64>()) as usize;
    pecahan.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, i) in pecahan.iter().take(sisa) {
        hasil[*i] += 1;
    }
    hasil
}

/// Dividen seorang anggota tiap bulan. Pembulatan dihitung dari jumlah
/// berjalan, supaya totalnya tidak bergeser dari porsi modal.
pub fn riwayat_anggota(siapa: Anggota) -> Vec<(Bulan, i64)> {
    let (mut berjalan, mut sebelum) = (0, 0);
    laporan()
        .iter()
        .map(|l| {
            berjalan += l.dividen(Investor::Grup);
            let kini = bagi_grup(berjalan)[siapa.0];
            let bulan_ini = kini - sebelum;
            sebelum = kini;
            (l.bulan, bulan_ini)
        })
        .collect()
}

pub fn riwayat(siapa: Investor) -> Vec<(Bulan, i64)> {
    laporan()
        .iter()
        .map(|l| (l.bulan, l.dividen(siapa)))
        .collect()
}

pub fn total_anggota(siapa: Anggota) -> i64 {
    bagi_grup(total(Investor::Grup))[siapa.0]
}

/// Titik balik modal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bep {
    pub bulan: Bulan,
    pub pembayaran_ke: usize,
}

/// Bulan pertama saat total dividen mencapai `modal`.
pub fn bep(riwayat: &[(Bulan, i64)], modal: i64) -> Option<Bep> {
    let mut jumlah = 0;
    riwayat.iter().enumerate().find_map(|(i, (bulan, nilai))| {
        jumlah += nilai;
        (jumlah >= modal).then_some(Bep {
            bulan: *bulan,
            pembayaran_ke: i + 1,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_sama_dengan_harapan() {
        assert_eq!(laporan().len(), harapan::JUMLAH_LAPORAN);
        assert_eq!(Investor::SEMUA.map(total), harapan::TOTAL_INVESTOR);
        let jumlah = |f: fn(&Laporan) -> i64| laporan().iter().map(f).sum::<i64>();
        assert_eq!(jumlah(|l| l.pendapatan), harapan::PENDAPATAN);
        assert_eq!(jumlah(|l| l.total_pendapatan), harapan::TOTAL_PENDAPATAN);
        assert_eq!(jumlah(|l| l.noi), harapan::NOI);
        assert_eq!(jumlah(|l| l.manager_fee), harapan::MANAGER_FEE);
    }

    #[test]
    fn saham_dan_modal_utuh() {
        assert_eq!(
            Investor::SEMUA
                .iter()
                .map(|i| i.saham_permil())
                .sum::<i64>(),
            1000
        );
        assert_eq!(Investor::SEMUA.iter().map(|i| i.modal()).sum::<i64>(), RAB);
        assert_eq!(
            Anggota::SEMUA.iter().map(|a| a.modal()).sum::<i64>(),
            modal_grup()
        );
    }

    #[test]
    fn dividen_mengikuti_aturan() {
        for l in laporan() {
            for i in Investor::SEMUA {
                if l.bagi_hasil() {
                    let aturan = l.laba_setelah_fee() * i.saham_permil() / 1000;
                    assert!(
                        (l.dividen(i) - aturan).abs() <= 1,
                        "{} {i:?}",
                        l.bulan.pendek()
                    );
                } else {
                    assert_eq!(
                        l.dividen(i),
                        i.dividen_tetap(),
                        "{} {i:?}",
                        l.bulan.pendek()
                    );
                }
            }
            assert!(
                !l.bagi_hasil() || l.sisa().abs() <= 1,
                "{}",
                l.bulan.pendek()
            );
        }
    }

    #[test]
    fn noi_konsisten_dengan_rinciannya() {
        for l in laporan() {
            let selisih = l.total_pendapatan - l.hpp - l.biaya - l.noi;
            assert!(selisih.abs() <= 2, "{} selisih {selisih}", l.bulan.pendek());
        }
    }

    #[test]
    fn bep_sama_dengan_harapan() {
        let (bulan, pembayaran_ke) = harapan::BEP_GRUP;
        let harapan = Some(Bep {
            bulan,
            pembayaran_ke,
        });
        assert_eq!(bep(&riwayat(Investor::Grup), modal_grup()), harapan);
        for a in Anggota::SEMUA {
            assert_eq!(bep(&riwayat_anggota(a), a.modal()), harapan, "{a:?}");
        }
        assert_eq!(bep(&riwayat(Investor::Grup), i64::MAX), None);
    }

    #[test]
    fn anggota_berjumlah_tepat() {
        assert_eq!(Anggota::SEMUA.map(total_anggota), harapan::TOTAL_ANGGOTA);
        let riwayat = Anggota::SEMUA.map(riwayat_anggota);
        for (a, r) in Anggota::SEMUA.iter().zip(&riwayat) {
            assert_eq!(r.iter().map(|r| r.1).sum::<i64>(), total_anggota(*a));
        }
        for (i, l) in laporan().iter().enumerate() {
            let jumlah: i64 = riwayat.iter().map(|r| r[i].1).sum();
            assert_eq!(jumlah, l.dividen(Investor::Grup));
        }
    }
}
