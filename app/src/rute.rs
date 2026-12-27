//! Rute berbasis hash, supaya tombol kembali di HP menutup detail.
//! Bentuknya `#/{tab}` atau `#/{tab}/{detail}`.

use dividen_core::{Anggota, Bulan, Investor, laporan};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Beranda,
    Investor,
    Bulanan,
    Info,
}

impl Tab {
    pub const SEMUA: [Self; 4] = [Self::Beranda, Self::Investor, Self::Bulanan, Self::Info];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Beranda => "beranda",
            Self::Investor => "investor",
            Self::Bulanan => "bulanan",
            Self::Info => "info",
        }
    }

    pub fn nama(self) -> &'static str {
        match self {
            Self::Beranda => "Beranda",
            Self::Investor => "Investor",
            Self::Bulanan => "Bulanan",
            Self::Info => "Info",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    Bulan(Bulan),
    Investor(Investor),
    Anggota(Anggota),
}

impl Detail {
    pub fn slug(self) -> String {
        match self {
            Self::Bulan(b) => format!("{}-{:02}", b.tahun, b.bulan),
            Self::Investor(Investor::Grup) => "grup".into(),
            Self::Investor(i) => i.nama().to_lowercase(),
            Self::Anggota(a) => a.nama().to_lowercase(),
        }
    }

    fn dari_slug(slug: &str) -> Option<Self> {
        Investor::SEMUA
            .into_iter()
            .map(Self::Investor)
            .chain(Anggota::SEMUA.into_iter().map(Self::Anggota))
            .chain(laporan().iter().map(|l| Self::Bulan(l.bulan)))
            .find(|d| d.slug() == slug)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rute {
    pub tab: Tab,
    pub detail: Option<Detail>,
}

impl Rute {
    /// Hash yang tidak dikenal jatuh ke Beranda.
    pub fn dari_hash(hash: &str) -> Self {
        let mut bagian = hash.trim_start_matches('#').trim_matches('/').split('/');
        let slug = bagian.next().unwrap_or_default();
        let tab = Tab::SEMUA
            .into_iter()
            .find(|t| t.slug() == slug)
            .unwrap_or(Tab::Beranda);
        Self {
            tab,
            detail: bagian.next().and_then(Detail::dari_slug),
        }
    }
}

pub fn tautan(tab: Tab, detail: Option<Detail>) -> String {
    match detail {
        Some(d) => format!("#/{}/{}", tab.slug(), d.slug()),
        None => format!("#/{}", tab.slug()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rute_bolak_balik() {
        let detail = Investor::SEMUA
            .map(Detail::Investor)
            .into_iter()
            .chain(Anggota::SEMUA.map(Detail::Anggota))
            .chain(laporan().iter().map(|l| Detail::Bulan(l.bulan)))
            .map(Some)
            .chain([None]);
        for d in detail {
            for t in Tab::SEMUA {
                assert_eq!(Rute::dari_hash(&tautan(t, d)), Rute { tab: t, detail: d });
            }
        }
    }

    #[test]
    fn hash_asing_ke_beranda() {
        for h in ["", "#", "#/", "#/xyz", "#/beranda/2031-01"] {
            assert_eq!(
                Rute::dari_hash(h),
                Rute {
                    tab: Tab::Beranda,
                    detail: None
                }
            );
        }
    }
}
