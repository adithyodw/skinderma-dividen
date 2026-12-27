//! Mengubah data JSON menjadi konstanta Rust saat build.
//!
//! Urutan sumber: variabel `DATA_DIVIDEN`, lalu `data/privat.json` (tidak
//! masuk Git), lalu `data/contoh.json` yang berisi angka karangan.

use serde::Deserialize;
use std::{env, fmt::Write, fs, path::Path};

const VARIABEL: &str = "DATA_DIVIDEN";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Data {
    contoh: bool,
    klinik: String,
    cabang: String,
    rab: i64,
    mulai_bagi_hasil: String,
    dividen_tetap: [i64; 3],
    grup: String,
    investor: [Investor; 3],
    anggota: Vec<Anggota>,
    info: Vec<String>,
    catatan: Vec<Catatan>,
    harapan: Harapan,
    laporan: Vec<Laporan>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Investor {
    nama: String,
    keterangan: Option<String>,
    saham_permil: i64,
    modal_dihitung: bool,
    catatan: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Anggota {
    nama: String,
    modal: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catatan {
    tahun: u16,
    bulan: Vec<u8>,
    isi: String,
}

/// Angka hasil pemeriksaan manual, dicocokkan oleh tes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Harapan {
    jumlah_laporan: usize,
    total_investor: [i64; 3],
    total_anggota: Vec<i64>,
    pendapatan: i64,
    total_pendapatan: i64,
    noi: i64,
    manager_fee: i64,
    bep_grup: (String, usize),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Laporan {
    bulan: String,
    pendapatan: i64,
    total_pendapatan: i64,
    hpp: i64,
    biaya: i64,
    noi: i64,
    manager_fee: i64,
    dividen: [i64; 3],
}

fn bulan(teks: &str) -> (u16, u8) {
    teks.split_once('-')
        .and_then(|(t, b)| Some((t.parse().ok()?, b.parse().ok()?)))
        .filter(|(_, b)| (1..=12).contains(b))
        .unwrap_or_else(|| panic!("bulan \"{teks}\" harus YYYY-MM"))
}

fn kode_bulan(teks: &str) -> String {
    let (t, b) = bulan(teks);
    format!("Bulan {{ tahun: {t}, bulan: {b} }}")
}

fn main() {
    let akar = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let privat = akar.join("privat.json");
    println!("cargo::rerun-if-env-changed={VARIABEL}");
    println!("cargo::rerun-if-env-changed=VERCEL_ENV");
    println!("cargo::rerun-if-changed={}", akar.display());

    let isi = match env::var(VARIABEL) {
        Ok(teks) if !teks.trim().is_empty() => teks,
        _ if privat.exists() => fs::read_to_string(privat).expect("privat.json tidak terbaca"),
        _ => fs::read_to_string(akar.join("contoh.json")).expect("contoh.json tidak terbaca"),
    };
    // Pesan serde hanya menyebut baris dan kolom, jadi isi data tidak ikut ke log.
    let d: Data = match serde_json::from_str(&isi) {
        Ok(d) => d,
        Err(e) => panic!(
            "data tidak valid di baris {} kolom {}",
            e.line(),
            e.column()
        ),
    };
    if env::var("VERCEL_ENV").as_deref() == Ok("production") {
        assert!(
            !d.contoh,
            "produksi butuh variabel {VARIABEL} berisi data asli"
        );
    }

    assert!(!d.laporan.is_empty(), "belum ada laporan");
    for w in d.laporan.windows(2) {
        let (t, b) = bulan(&w[0].bulan);
        let harus = if b == 12 { (t + 1, 1) } else { (t, b + 1) };
        assert!(
            bulan(&w[1].bulan) == harus,
            "bulan setelah {} tidak berurutan",
            w[0].bulan
        );
    }

    let mut k = String::new();
    let n = d.anggota.len();
    writeln!(k, "pub const CONTOH: bool = {};", d.contoh).unwrap();
    writeln!(k, "pub const KLINIK: &str = {:?};", d.klinik).unwrap();
    writeln!(k, "pub const CABANG: &str = {:?};", d.cabang).unwrap();
    writeln!(k, "pub const GRUP: &str = {:?};", d.grup).unwrap();
    writeln!(k, "pub const RAB: i64 = {};", d.rab).unwrap();
    writeln!(
        k,
        "pub const DIVIDEN_TETAP: [i64; 3] = {:?};",
        d.dividen_tetap
    )
    .unwrap();
    writeln!(
        k,
        "pub const MULAI_BAGI_HASIL: Bulan = {};",
        kode_bulan(&d.mulai_bagi_hasil)
    )
    .unwrap();
    writeln!(k, "pub const INFO: &[&str] = &{:?};", d.info).unwrap();
    writeln!(k, "static INVESTOR: [DataInvestor; 3] = [").unwrap();
    for i in &d.investor {
        writeln!(
            k,
            "DataInvestor {{ nama: {:?}, keterangan: {:?}, saham_permil: {}, modal_dihitung: {}, catatan: {:?} }},",
            i.nama, i.keterangan, i.saham_permil, i.modal_dihitung, i.catatan
        )
        .unwrap();
    }
    writeln!(k, "];\npub const JUMLAH_ANGGOTA: usize = {n};").unwrap();
    writeln!(k, "static ANGGOTA: [(&str, i64); JUMLAH_ANGGOTA] = [").unwrap();
    for a in &d.anggota {
        writeln!(k, "({:?}, {}),", a.nama, a.modal).unwrap();
    }
    writeln!(k, "];\nstatic CATATAN: &[Catatan] = &[").unwrap();
    for c in &d.catatan {
        writeln!(
            k,
            "Catatan {{ tahun: {}, bulan: &{:?}, isi: {:?} }},",
            c.tahun, c.bulan, c.isi
        )
        .unwrap();
    }
    writeln!(k, "];\nstatic LAPORAN: [Laporan; {}] = [", d.laporan.len()).unwrap();
    for l in &d.laporan {
        writeln!(
            k,
            "Laporan {{ bulan: {}, pendapatan: {}, total_pendapatan: {}, hpp: {}, biaya: {}, noi: {}, manager_fee: {}, dividen: {:?} }},",
            kode_bulan(&l.bulan), l.pendapatan, l.total_pendapatan, l.hpp, l.biaya, l.noi, l.manager_fee, l.dividen
        )
        .unwrap();
    }
    writeln!(k, "];").unwrap();

    let h = &d.harapan;
    writeln!(k, "#[cfg(test)]\nmod harapan {{\nuse super::Bulan;").unwrap();
    writeln!(k, "pub const JUMLAH_LAPORAN: usize = {};", h.jumlah_laporan).unwrap();
    writeln!(
        k,
        "pub const TOTAL_INVESTOR: [i64; 3] = {:?};",
        h.total_investor
    )
    .unwrap();
    writeln!(
        k,
        "pub const TOTAL_ANGGOTA: &[i64] = &{:?};",
        h.total_anggota
    )
    .unwrap();
    for (nama, nilai) in [
        ("PENDAPATAN", h.pendapatan),
        ("TOTAL_PENDAPATAN", h.total_pendapatan),
        ("NOI", h.noi),
        ("MANAGER_FEE", h.manager_fee),
    ] {
        writeln!(k, "pub const {nama}: i64 = {nilai};").unwrap();
    }
    writeln!(
        k,
        "pub const BEP_GRUP: (Bulan, usize) = ({}, {});\n}}",
        kode_bulan(&h.bep_grup.0),
        h.bep_grup.1
    )
    .unwrap();

    let tujuan = Path::new(&env::var("OUT_DIR").unwrap()).join("data.rs");
    fs::write(tujuan, k).unwrap();
}
