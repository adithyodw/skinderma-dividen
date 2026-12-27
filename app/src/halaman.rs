use dividen_core::{format::*, *};
use leptos::prelude::*;

use crate::grafik::{Donat, Grafik, Kolom, garis_kecil};
use crate::rute::{Detail, Tab, tautan};

pub fn warna(i: Investor) -> &'static str {
    match i {
        Investor::Grup => "w-satu",
        Investor::Kedua => "w-dua",
        Investor::Ketiga => "w-tiga",
    }
}

/// Nama investor beserta keterangannya, misalnya anggota grup.
pub fn nama_investor(i: Investor) -> impl IntoView {
    let anggota = i.keterangan().map(|k| view! { <small>" "{k}</small> });
    view! { <span class="nama">{i.nama()}{anggota}</span> }
}

/// Batang satu utuh yang dibagi menurut nilai. Bagian nol tidak digambar.
pub fn batang_bagi(nilai: [i64; 3]) -> impl IntoView {
    Investor::SEMUA
        .into_iter()
        .zip(nilai)
        .filter(|(_, n)| *n > 0)
        .map(|(i, n)| {
            view! { <i class=warna(i) style:flex-grow=n.to_string()></i> }
        })
        .collect_view()
}

fn daftar_tahun() -> Vec<u16> {
    let mut t: Vec<u16> = laporan().iter().map(|l| l.bulan.tahun).collect();
    t.dedup();
    t
}

fn rentang(l: &[&Laporan]) -> String {
    match (l.first(), l.last()) {
        (Some(a), Some(b)) => format!("{} sampai {}", a.bulan.pendek(), b.bulan.pendek()),
        _ => String::new(),
    }
}

/// Meter modal kembali. Garis tegak menandai 100% modal.
pub fn meter(diterima: i64, modal: i64, kelas: &'static str) -> impl IntoView {
    let skala = diterima.max(modal) as f64;
    let isi = diterima as f64 / skala * 100.0;
    let batas = modal as f64 / skala * 100.0;
    view! {
        <div
            class="meter"
            role="img"
            aria-label=format!("Dividen {} dari modal", persen(diterima, modal, 0))
        >
            <i class=kelas style:width=format!("{isi:.2}%")></i>
            {(batas < 100.0).then(|| view! { <b style:left=format!("{batas:.2}%")></b> })}
        </div>
    }
}

fn judul_halaman(judul: &'static str, ket: String) -> impl IntoView {
    view! { <div class="judul"><h2>{judul}</h2><p>{ket}</p></div> }
}

/// Dividen satu laporan untuk saringan terpilih (`None` berarti semua).
fn nilai_saringan(l: &Laporan, s: Option<Investor>) -> i64 {
    s.map_or(l.total_dividen(), |i| l.dividen(i))
}

pub fn beranda(saringan: RwSignal<Option<Investor>>) -> impl IntoView {
    view! {
        <div class="strip" role="group" aria-label="Pilih investor">
            {std::iter::once(None)
                .chain(Investor::SEMUA.into_iter().map(Some))
                .map(|s| view! {
                    <button
                        aria-pressed=move || (saringan.get() == s).to_string()
                        on:click=move |_| saringan.set(s)
                    >
                        {s.map_or("Semua", Investor::nama)}
                    </button>
                })
                .collect_view()}
        </div>
        {move || {
            let s = saringan.get();
            view! {
                <div class="judul">
                    <h2>{match s {
                        None => "Dividen investor".into_any(),
                        Some(i) => nama_investor(i).into_any(),
                    }}</h2>
                    <p>{format!("{} laporan bulanan, {} sampai {}", laporan().len(), bulan_pertama().pendek(), bulan_terakhir().pendek())}</p>
                </div>
                {hero(s)}
                {angka_utama(s)}
                {match s {
                    None => semua_investor().into_any(),
                    Some(i) => modal_kembali(i).into_any(),
                }}
                {tren(s)}
            }
        }}
    }
}

fn hero(s: Option<Investor>) -> impl IntoView {
    let (tahun, set_tahun) = signal(None::<u16>);
    let pilih = move || -> Vec<&'static Laporan> {
        laporan()
            .iter()
            .filter(|l| tahun.get().is_none_or(|t| l.bulan.tahun == t))
            .collect()
    };
    let nilai = move || {
        pilih()
            .iter()
            .map(|l| nilai_saringan(l, s))
            .collect::<Vec<_>>()
    };
    view! {
        <section class="hero">
            <div class="baris">
                <h3>"Total dividen"</h3>
                <label class="pilih">
                    <span class="sr">"Tahun"</span>
                    <select on:change=move |e| set_tahun.set(event_target_value(&e).parse().ok())>
                        <option value="">"Semua tahun"</option>
                        {daftar_tahun()
                            .into_iter()
                            .map(|t| view! { <option value=t.to_string()>{t.to_string()}</option> })
                            .collect_view()}
                    </select>
                    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m6 9.5 6 6 6-6"/></svg>
                </label>
            </div>
            <strong>{move || rupiah_juta(nilai().iter().sum())}</strong>
            <p>{move || rentang(&pilih())}</p>
            {move || garis_kecil(&nilai())}
        </section>
    }
}

fn kotak(label: String, nilai: String, ikon: &'static str) -> impl IntoView {
    view! {
        <div class="kotak">
            <dt>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d=ikon/></svg>
                {label}
            </dt>
            <dd>{nilai}</dd>
        </div>
    }
}

const KALENDER: &str = "M5 6h14v13H5zM5 10.5h14M8.5 3.5V7M15.5 3.5V7";
const DOMPET: &str = "M4 7.5h16V19H4zM4 7.5 16 4v3.5M15 13.2h1.5";
const LINGKAR: &str = "M12 4a8 8 0 1 0 8 8h-8zM15 3.6A8 8 0 0 1 20.4 9H15z";
const PUTAR: &str =
    "M5 12a7 7 0 0 1 12-5l2.5 2.5M19.5 5v4.5H15M19 12a7 7 0 0 1-12 5l-2.5-2.5M4.5 19v-4.5H9";
const BERKAS: &str = "M6 3.5h8l4 4V20.5H6zM14 3.5v4h4M9 12h6M9 16h6";

fn angka_utama(s: Option<Investor>) -> impl IntoView {
    let akhir = &laporan()[laporan().len() - 1];
    let modal = s.map_or(RAB, Investor::modal);
    let diterima = s.map_or(total_semua(), total);
    view! {
        <dl class="kotak-kotak">
            {kotak(akhir.bulan.pendek(), rupiah_juta(nilai_saringan(akhir, s)), KALENDER)}
            {match s {
                None => kotak("Laporan".into(), laporan().len().to_string(), BERKAS),
                Some(i) => kotak("Saham".into(), persen(i.saham_permil(), 1000, 1), LINGKAR),
            }}
            {kotak(if s.is_some() { "Modal" } else { "RAB" }.into(), rupiah_juta(modal), DOMPET)}
            {kotak(if s.is_some() { "Dari modal" } else { "Dari RAB" }.into(), persen(diterima, modal, 0), PUTAR)}
        </dl>
    }
}

fn semua_investor() -> impl IntoView {
    view! {
        <h2 class="bagian">"Pembagian dividen"</h2>
        <section class="kartu donat-kartu">
            <Donat
                nilai=Investor::SEMUA.map(total).to_vec()
                kelas=Investor::SEMUA.map(warna).to_vec()
                tengah="3"
                bawah="investor"
            />
            <ul>
                {Investor::SEMUA
                    .map(|i| view! {
                        <li>
                            <a href=tautan(Tab::Beranda, Some(Detail::Investor(i)))>
                                <i class=format!("titik {}", warna(i))></i>
                                <span class="nama">{nama_investor(i)}<small class="jumlah">{rupiah_juta(total(i))}</small></span>
                                <b>{persen(total(i), total_semua(), 0)}</b>
                            </a>
                        </li>
                    })
                    .collect_view()}
            </ul>
        </section>
        {modal_kembali(Investor::Grup)}
    }
}

fn modal_kembali(i: Investor) -> impl IntoView {
    let (diterima, modal) = (total(i), i.modal());
    let titik = bep(&riwayat(i), modal);
    view! {
        <h2 class="bagian">"Modal kembali"</h2>
        <a class="kartu" href=tautan(Tab::Beranda, Some(Detail::Investor(i)))>
            <div class="baris">
                <span class="redup-teks">{i.nama()}</span>
                {match titik {
                    Some(_) => view! {
                        <span class="lencana baik">
                            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5 10 17.5 19 7.5"/></svg>
                            "Sudah BEP"
                        </span>
                    }.into_any(),
                    None => view! { <span class="lencana">"Belum BEP"</span> }.into_any(),
                }}
            </div>
            <p class="angka">{persen(diterima, modal, 0)}<small>" dari modal "{rupiah_juta(modal)}</small></p>
            {meter(diterima, modal, warna(i))}
            <p class="ket">
                {match titik {
                    Some(t) => format!(
                        "Modal kembali di pembayaran ke-{}, {}. Lebih dari modal: {}.",
                        t.pembayaran_ke, t.bulan.panjang(), rupiah_juta(diterima - modal),
                    ),
                    None => format!("Kurang {} lagi untuk kembali modal.", rupiah_juta(modal - diterima)),
                }}
                {i.modal_dihitung().then_some(" Modal dihitung dari saham × RAB.")}
            </p>
        </a>
        {(i == Investor::Grup).then(|| daftar_anggota(Tab::Beranda))}
    }
}

fn daftar_anggota(tab: Tab) -> impl IntoView {
    view! {
        <h2 class="bagian">"Di dalam "{GRUP}</h2>
        <section class="kartu">
            <ul class="daftar">
                {Anggota::SEMUA
                    .map(|a| view! {
                        <li>
                            <a href=tautan(tab, Some(Detail::Anggota(a)))>
                                <span class="inisial" aria-hidden="true">{a.nama()[..1].to_string()}</span>
                                <span class="nama">
                                    {a.nama()}
                                    <small>{format!("Modal {} · {}", rupiah_juta(a.modal()), persen(a.modal(), modal_grup(), 2))}</small>
                                </span>
                                <b>{rupiah_juta(total_anggota(a))}</b>
                            </a>
                        </li>
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}

fn tren(s: Option<Investor>) -> impl IntoView {
    let (tahun, set_tahun) = signal(None::<u16>);
    let seri: Vec<Investor> = s.map_or(Investor::SEMUA.to_vec(), |i| vec![i]);
    let seri = StoredValue::new(seri);
    view! {
        <h2 class="bagian">"Dividen per bulan"</h2>
        <section class="kartu">
            {pilihan_tahun(tahun, set_tahun)}
            {move || {
                let seri = seri.get_value();
                let kolom = laporan()
                    .iter()
                    .filter(|l| tahun.get().is_none_or(|t| l.bulan.tahun == t))
                    .map(|l| Kolom { bulan: l.bulan, nilai: seri.iter().map(|i| l.dividen(*i)).collect() })
                    .collect::<Vec<_>>();
                view! {
                    <Grafik
                        kolom=kolom
                        seri=seri.iter().map(|i| (i.nama(), warna(*i))).collect()
                        judul=format!("Dividen per bulan, {}", s.map_or("semua investor", Investor::nama))
                    />
                }
            }}
        </section>
    }
}

fn pilihan_tahun(
    tahun: ReadSignal<Option<u16>>,
    set_tahun: WriteSignal<Option<u16>>,
) -> impl IntoView {
    view! {
        <div class="pilihan" role="group" aria-label="Pilih tahun">
            {std::iter::once(None)
                .chain(daftar_tahun().into_iter().map(Some))
                .map(|t| view! {
                    <button
                        aria-pressed=move || (tahun.get() == t).to_string()
                        on:click=move |_| set_tahun.set(t)
                    >
                        {t.map_or("Semua".to_string(), |t| t.to_string())}
                    </button>
                })
                .collect_view()}
        </div>
    }
}

pub fn daftar_investor() -> impl IntoView {
    view! {
        {judul_halaman("Investor", format!("Dividen sampai {}", bulan_terakhir().panjang()))}
        {Investor::SEMUA
            .map(|i| {
                let t = total(i);
                view! {
                    <a class="kartu" href=tautan(Tab::Investor, Some(Detail::Investor(i)))>
                        <div class="baris">
                            <h3 class="bertitik"><i class=format!("titik {}", warna(i))></i>{nama_investor(i)}</h3>
                            <span class="lencana">{persen(i.saham_permil(), 1000, 1)}</span>
                        </div>
                        <p class="angka">{rupiah_juta(t)}</p>
                        {meter(t, i.modal(), warna(i))}
                        <p class="ket">
                            {format!("{} dari modal {}", persen(t, i.modal(), 0), rupiah_juta(i.modal()))}
                            {i.modal_dihitung().then_some(" (saham × RAB)")}
                        </p>
                    </a>
                }
            })
            .collect_view()}
        {daftar_anggota(Tab::Investor)}
    }
}

pub fn bulanan() -> impl IntoView {
    let (tahun, set_tahun) = signal(Some(bulan_terakhir().tahun));
    let pilih = move || -> Vec<&'static Laporan> {
        laporan()
            .iter()
            .filter(|l| tahun.get().is_none_or(|t| l.bulan.tahun == t))
            .collect()
    };
    view! {
        {judul_halaman("Laporan bulanan", "Dividen dan laba rugi tiap bulan".into())}
        {pilihan_tahun(tahun, set_tahun)}
        <p class="ringkas">
            <span>{move || rentang(&pilih())}</span>
            <b>{move || rupiah_juta(pilih().iter().map(|l| l.total_dividen()).sum())}</b>
        </p>
        {move || pilih().into_iter().rev().map(kartu_bulan).collect_view()}
    }
}

fn kartu_bulan(l: &'static Laporan) -> impl IntoView {
    let ada_catatan = catatan_bulan(l.bulan).next().is_some();
    view! {
        <a class="kartu bulan" href=tautan(Tab::Bulanan, Some(Detail::Bulan(l.bulan)))>
            <div class="baris">
                <h3>
                    <svg viewBox="0 0 24 24" aria-hidden="true"><path d=KALENDER/></svg>
                    {l.bulan.panjang()}
                </h3>
                {ada_catatan.then(|| view! { <span class="lencana ada-catatan">"Ada catatan"</span> })}
                <svg class="panah" viewBox="0 0 24 24" aria-hidden="true"><path d="m9.5 6 6 6-6 6"/></svg>
            </div>
            <p class="angka">{rupiah_juta(l.total_dividen())}</p>
            <div class="bagi" aria-hidden="true">{batang_bagi(Investor::SEMUA.map(|i| l.dividen(i)))}</div>
            <p class="ket">
                {if l.bagi_hasil() { "Bagi hasil. " } else { "Dividen tetap. " }}
                {format!("NOI {}", rupiah_juta(l.noi))}
            </p>
        </a>
    }
}

pub fn info() -> impl IntoView {
    let sisa: i64 = laporan()
        .iter()
        .filter(|l| !l.bagi_hasil())
        .map(Laporan::sisa)
        .sum();
    let tetap = laporan().iter().filter(|l| !l.bagi_hasil()).count();
    let sebelum = laporan()
        .iter()
        .rfind(|l| !l.bagi_hasil())
        .map_or(bulan_pertama(), |l| l.bulan);
    let daftar = |v: Vec<String>| v.join(", ");
    let tetap_per_investor = daftar(
        Investor::SEMUA
            .into_iter()
            .filter(|i| i.dividen_tetap() > 0)
            .map(|i| format!("{} {}", i.nama(), rupiah_juta(i.dividen_tetap())))
            .collect(),
    );
    let saham = daftar(
        Investor::SEMUA
            .map(|i| format!("{} {}", i.nama(), persen(i.saham_permil(), 1000, 1)))
            .to_vec(),
    );
    let modal = daftar(
        Anggota::SEMUA
            .map(|a| format!("{} {}", a.nama(), rupiah_juta(a.modal())))
            .to_vec(),
    );

    view! {
        {judul_halaman("Info", "Aturan, asumsi, dan catatan laporan".into())}

        <section class="kartu teks">
            <h2>"Aturan dividen"</h2>
            <h3>{format!("{} sampai {}", bulan_pertama().pendek(), sebelum.pendek())}</h3>
            <p>
                {format!(
                    "Tetap {} per bulan selama {tetap} bulan: {tetap_per_investor}.",
                    rupiah_juta(DIVIDEN_TETAP.iter().sum()),
                )}
            </p>
            <h3>{format!("Mulai {}", MULAI_BAGI_HASIL.pendek())}</h3>
            <p>{format!("Laba setelah manager fee 10% dibagi menurut saham: {saham}.")}</p>
            <h3>"Di dalam "{GRUP}</h3>
            <p>{format!("Dividen dibagi menurut modal: {modal}.")}</p>
        </section>

        <section class="kartu teks">
            <h2>"Cara membaca angka"</h2>
            <ul>
                {INFO.iter().map(|i| view! { <li>{*i}</li> }).collect_view()}
                <li>{format!("Sampai {} ada sisa laba {} setelah dividen. Laporan tidak menyebut sisa itu untuk siapa, jadi tidak dihitung sebagai dividen.", sebelum.panjang(), rupiah_juta(sisa))}</li>
            </ul>
        </section>

        <section class="kartu teks">
            <h2>"Catatan laporan"</h2>
            <p>"Hal yang perlu dicek di laporan aslinya. Angka di aplikasi mengikuti laporan apa adanya."</p>
            <dl>
                {catatan()
                    .iter()
                    .map(|c| view! { <dt>{c.judul()}</dt><dd>{c.isi}</dd> })
                    .collect_view()}
            </dl>
        </section>
    }
}
