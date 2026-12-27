//! Isi lembar detail bulan, investor, dan anggota grup.

use dividen_core::{format::*, *};
use leptos::prelude::*;

use crate::grafik::{Grafik, Kolom};
use crate::halaman::{batang_bagi, meter, nama_investor, warna};
use crate::rute::{Detail, Tab, tautan};

pub fn isi(d: Detail, tab: Tab) -> AnyView {
    match d {
        Detail::Bulan(b) => bulan(b).into_any(),
        Detail::Investor(i) => investor(i, tab).into_any(),
        Detail::Anggota(a) => anggota(a).into_any(),
    }
}

fn baris(label: &'static str, nilai: String) -> impl IntoView {
    view! { <div><dt>{label}</dt><dd>{nilai}</dd></div> }
}

fn bulan(b: Bulan) -> impl IntoView {
    laporan().iter().position(|l| l.bulan == b).map(|posisi| {
        let l = &laporan()[posisi];
        let porsi = Anggota::SEMUA.map(|a| (a, riwayat_anggota(a)[posisi].1));
        view! {
            <p class="atas">{if l.bagi_hasil() { "Bagi hasil" } else { "Dividen tetap" }}</p>
            <h2 id="judul-lembar">{l.bulan.panjang()}</h2>
            <p class="angka">{rupiah(l.total_dividen())}<small>" dividen"</small></p>
            <div class="bagi" aria-hidden="true">{batang_bagi(Investor::SEMUA.map(|i| l.dividen(i)))}</div>
            <ul class="daftar rapat">
                {Investor::SEMUA
                    .map(|i| view! {
                        <li>
                            <i class=format!("titik {}", warna(i))></i>
                            {nama_investor(i)}
                            <b>{rupiah(l.dividen(i))}</b>
                        </li>
                    })
                    .collect_view()}
            </ul>

            <h3>"Pembagian "{GRUP}</h3>
            <dl class="rincian">
                {porsi.map(|(a, n)| baris(a.nama(), rupiah(n))).collect_view()}
            </dl>

            <h3>"Laba rugi"</h3>
            <dl class="rincian">
                {baris("Pendapatan", rupiah(l.pendapatan))}
                {baris("Total pendapatan (dengan compliment)", rupiah(l.total_pendapatan))}
                {baris("HPP", rupiah(-l.hpp))}
                {baris("Biaya pengeluaran", rupiah(-l.biaya))}
                {baris("Laba operasional (NOI)", rupiah(l.noi))}
                {baris("Manager fee 10%", rupiah(-l.manager_fee))}
                <div class="jumlah"><dt>"Laba setelah fee"</dt><dd>{rupiah(l.laba_setelah_fee())}</dd></div>
                {(!l.bagi_hasil()).then(|| baris("Sisa setelah dividen", rupiah(l.sisa())))}
            </dl>
            {catatan_bulan(b).map(|c| view! { <p class="catatan"><b>"Catatan. "</b>{c.isi}</p> }).collect_view()}
        }
    })
}

/// Ringkasan yang sama untuk investor dan anggota grup.
fn ringkasan(
    riwayat: Vec<(Bulan, i64)>,
    modal: i64,
    modal_dihitung: bool,
    porsi: (&'static str, String),
    kelas: &'static str,
    nama: &'static str,
) -> impl IntoView {
    let diterima: i64 = riwayat.iter().map(|r| r.1).sum();
    let titik = bep(&riwayat, modal);
    let tetap: i64 = riwayat
        .iter()
        .filter(|r| r.0 < MULAI_BAGI_HASIL)
        .map(|r| r.1)
        .sum();
    let daftar: Vec<_> = riwayat.iter().rev().copied().collect();
    let kolom = riwayat
        .into_iter()
        .map(|(bulan, n)| Kolom {
            bulan,
            nilai: vec![n],
        })
        .collect();

    view! {
        <p class="angka">{rupiah(diterima)}</p>
        {meter(diterima, modal, kelas)}
        <p class="ket">
            {match titik {
                Some(t) => format!(
                    "{} dari modal. BEP di pembayaran ke-{}, {}.",
                    persen(diterima, modal, 0), t.pembayaran_ke, t.bulan.panjang(),
                ),
                None => format!("{} dari modal. Belum BEP, kurang {}.", persen(diterima, modal, 0), rupiah_juta(modal - diterima)),
            }}
        </p>
        <dl class="rincian">
            {baris(porsi.0, porsi.1)}
            {baris(if modal_dihitung { "Modal (saham × RAB)" } else { "Modal" }, rupiah(modal))}
            {baris("Dividen Feb 2024 – Mar 2026", rupiah(tetap))}
            {baris("Bagi hasil mulai Apr 2026", rupiah(diterima - tetap))}
            {(diterima > modal).then(|| baris("Lebih dari modal", rupiah(diterima - modal)))}
        </dl>
        <h3>"Dividen per bulan"</h3>
        <Grafik kolom=kolom seri=vec![(nama, kelas)] judul=format!("Dividen per bulan, {nama}")/>
        <details>
            <summary>"Lihat semua bulan"</summary>
            <dl class="rincian">
                {daftar
                    .into_iter()
                    .map(|(b, n)| view! { <div><dt>{b.panjang()}</dt><dd>{rupiah(n)}</dd></div> })
                    .collect_view()}
            </dl>
        </details>
    }
}

fn investor(i: Investor, tab: Tab) -> impl IntoView {
    view! {
        <p class="atas">"Investor "{KLINIK}</p>
        <h2 id="judul-lembar" class="bertitik"><i class=format!("titik {}", warna(i))></i>{nama_investor(i)}</h2>
        {ringkasan(
            riwayat(i), i.modal(), i.modal_dihitung(),
            ("Saham", persen(i.saham_permil(), 1000, 1)), warna(i), i.nama(),
        )}
        {i.catatan().map(|c| view! { <p class="catatan">{c}</p> })}
        {(i == Investor::Grup).then(|| view! {
            <h3>"Anggota grup"</h3>
            <ul class="daftar">
                {Anggota::SEMUA
                    .map(|a| view! {
                        <li>
                            <a href=tautan(tab, Some(Detail::Anggota(a)))>
                                <span class="inisial" aria-hidden="true">{a.nama()[..1].to_string()}</span>
                                <span class="nama">{a.nama()}<small>"Modal "{rupiah_juta(a.modal())}</small></span>
                                <b>{rupiah(total_anggota(a))}</b>
                            </a>
                        </li>
                    })
                    .collect_view()}
            </ul>
        })}
    }
}

fn anggota(a: Anggota) -> impl IntoView {
    view! {
        <p class="atas">"Anggota "{GRUP}</p>
        <h2 id="judul-lembar">{a.nama()}</h2>
        {ringkasan(
            riwayat_anggota(a), a.modal(), false,
            ("Porsi di grup", persen(a.modal(), modal_grup(), 2)), "w-satu", a.nama(),
        )}
    }
}
