//! Grafik kolom bertumpuk dividen per bulan. Tap satu kolom untuk nilainya.

use dividen_core::{Bulan, format::*};
use leptos::prelude::*;

const TINGGI: f64 = 150.0;
const LEBAR: f64 = 340.0;
/// Ruang angka sumbu di kanan.
const SUMBU: f64 = 34.0;

/// Satu kolom: bulan dan nilai tiap seri, dari bawah ke atas.
#[derive(Clone, PartialEq)]
pub struct Kolom {
    pub bulan: Bulan,
    pub nilai: Vec<i64>,
}

impl Kolom {
    fn total(&self) -> i64 {
        self.nilai.iter().sum()
    }
}

/// Langkah sumbu yang bulat, supaya ada dua sampai empat garis.
fn langkah(maks: i64) -> i64 {
    let mut satuan = 1_000_000;
    loop {
        for k in [1, 2, 5] {
            if maks <= satuan * k * 4 {
                return satuan * k;
            }
        }
        satuan *= 10;
    }
}

/// Persegi dengan sudut atas membulat dan dasar rata.
fn puncak(x: f64, y: f64, w: f64, h: f64) -> String {
    let r = (w / 2.0).min(4.0).min(h);
    format!(
        "M{x:.2} {b:.2}V{t:.2}Q{x:.2} {y:.2} {x1:.2} {y:.2}H{x2:.2}Q{x3:.2} {y:.2} {x3:.2} {t:.2}V{b:.2}Z",
        b = y + h,
        t = y + r,
        x1 = x + r,
        x2 = x + w - r,
        x3 = x + w,
    )
}

/// `seri` berisi nama dan kelas warna tiap seri.
#[component]
pub fn Grafik(
    kolom: Vec<Kolom>,
    seri: Vec<(&'static str, &'static str)>,
    judul: String,
) -> impl IntoView {
    let akhir = kolom.len().saturating_sub(1);
    let (pilih, set_pilih) = signal(akhir);
    let maks = kolom.iter().map(Kolom::total).max().unwrap_or(1).max(1);
    let langkah = langkah(maks);
    let atas = (maks + langkah - 1) / langkah * langkah;
    let slot = (LEBAR - SUMBU) / kolom.len().max(1) as f64;
    let tebal = (slot - 2.0).min(20.0);
    let y = move |n: i64| TINGGI - n as f64 / atas as f64 * (TINGGI - 8.0);

    let garis = (0..=atas / langkah)
        .map(|i| {
            let n = i * langkah;
            view! {
                <line class="garis" x1="0" x2=LEBAR - SUMBU + 4.0 y1=y(n) y2=y(n)/>
                <text class="sumbu" x=LEBAR y=y(n) + 3.5 text-anchor="end">{juta(n)}</text>
            }
        })
        .collect_view();

    let batang = kolom
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let x = i as f64 * slot + (slot - tebal) / 2.0;
            let terisi = k.nilai.iter().rposition(|n| *n > 0);
            let mut dasar = 0;
            let isi = k
                .nilai
                .iter()
                .enumerate()
                .filter(|(_, n)| **n > 0)
                .map(|(s, n)| {
                    let (bawah, puncak_y) = (y(dasar), y(dasar + n));
                    // Celah tipis antar bagian, bukan garis tepi.
                    let celah = if dasar > 0 { 1.5 } else { 0.0 };
                    dasar += n;
                    let h = (bawah - puncak_y - celah).max(0.8);
                    let d = if Some(s) == terisi {
                        puncak(x, puncak_y, tebal, h)
                    } else {
                        format!("M{x:.2} {puncak_y:.2}h{tebal:.2}v{h:.2}h-{tebal:.2}Z")
                    };
                    view! { <path class=seri[s].1 d=d/> }
                })
                .collect_view();
            view! {
                <g
                    class="kolom"
                    class:redup=move || pilih.get() != i
                    on:click=move |_| set_pilih.set(i)
                    on:pointerenter=move |_| set_pilih.set(i)
                >
                    <rect class="sentuh" x=i as f64 * slot y="0" width=slot height=TINGGI + 20.0/>
                    {isi}
                </g>
            }
        })
        .collect_view();

    // Label waktu: tiap Januari bila lebih dari setahun, selain itu tiap bulan.
    let panjang = kolom.len() > 12;
    let label = kolom
        .iter()
        .enumerate()
        .filter(|(i, k)| !panjang || k.bulan.bulan == 1 || *i == 0)
        .map(|(i, k)| {
            let teks = if panjang {
                k.bulan.tahun.to_string()
            } else {
                k.bulan.singkat().to_string()
            };
            let (x, jangkar) = if panjang {
                (i as f64 * slot + 1.0, "start")
            } else {
                ((i as f64 + 0.5) * slot, "middle")
            };
            view! { <text class="sumbu" x=x y=TINGGI + 16.0 text-anchor=jangkar>{teks}</text> }
        })
        .collect_view();

    let (n_kolom, n_seri) = (kolom.len(), seri.len());
    let nilai = StoredValue::new(kolom);
    let rincian = seri
        .into_iter()
        .enumerate()
        .map(|(s, (nama, kelas))| {
            view! {
                <li>
                    <i class=format!("titik {kelas}")></i>
                    <span>{nama}</span>
                    <b>{move || nilai.with_value(|k| juta(k[pilih.get()].nilai[s]))}</b>
                </li>
            }
        })
        .collect_view();

    view! {
        <figure class="grafik">
            <figcaption aria-live="polite">
                <span>{move || nilai.with_value(|k| k[pilih.get()].bulan.panjang())}</span>
                <strong>{move || nilai.with_value(|k| rupiah_juta(k[pilih.get()].total()))}</strong>
            </figcaption>
            <svg
                viewBox=format!("0 0 {LEBAR} {}", TINGGI + 20.0)
                role="slider"
                tabindex="0"
                aria-label=judul
                aria-valuemin="1"
                aria-valuemax=n_kolom
                aria-valuenow=move || pilih.get() + 1
                aria-valuetext=move || {
                    nilai.with_value(|k| {
                        let k = &k[pilih.get()];
                        format!("{}, {}", k.bulan.panjang(), rupiah(k.total()))
                    })
                }
                on:keydown=move |e| {
                    let i = pilih.get_untracked();
                    let baru = match e.key().as_str() {
                        "ArrowLeft" | "ArrowDown" => i.saturating_sub(1),
                        "ArrowRight" | "ArrowUp" => (i + 1).min(akhir),
                        "Home" => 0,
                        "End" => akhir,
                        _ => return,
                    };
                    e.prevent_default();
                    set_pilih.set(baru);
                }
            >
                {garis}
                {batang}
                {label}
            </svg>
            {(n_seri > 1).then(|| view! { <ul class="legenda">{rincian}</ul> })}
            <p class="satuan">"Sumbu dalam juta rupiah. Tap kolom untuk melihat nilainya."</p>
        </figure>
    }
}

/// Garis kecil di kartu utama. Titik lurus antar bulan, tanpa penghalusan,
/// supaya bentuknya sesuai data. Sumbunya mulai dari nol.
pub fn garis_kecil(nilai: &[i64]) -> impl IntoView + use<> {
    const W: f64 = 340.0;
    const H: f64 = 80.0;
    let maks = nilai.iter().copied().max().unwrap_or(0).max(1) as f64;
    let jarak = (W - 12.0) / (nilai.len().max(2) - 1) as f64;
    let titik: Vec<(f64, f64)> = nilai
        .iter()
        .enumerate()
        .map(|(i, n)| (i as f64 * jarak, H - 4.0 - *n as f64 / maks * (H - 14.0)))
        .collect();
    let garis: String = titik
        .iter()
        .enumerate()
        .map(|(i, (x, y))| format!("{}{x:.1} {y:.1}", if i == 0 { 'M' } else { 'L' }))
        .collect();
    let (ux, uy) = titik.last().copied().unwrap_or_default();
    view! {
        <svg class="garis-kecil" viewBox=format!("0 0 {W} {H}") aria-hidden="true">
            <path class="luas" d=format!("{garis}V{H}H0Z")/>
            <path class="tepi" d=garis.clone()/>
            <circle cx=ux cy=uy r="5"/>
        </svg>
    }
}

/// Donat porsi. Angkanya ditulis di daftar sebelahnya.
#[component]
pub fn Donat(
    nilai: Vec<i64>,
    kelas: Vec<&'static str>,
    tengah: &'static str,
    bawah: &'static str,
) -> impl IntoView {
    const R: f64 = 48.0;
    let keliling = std::f64::consts::TAU * R;
    let jumlah = nilai.iter().sum::<i64>().max(1) as f64;
    let mut mulai = 0.0;
    let busur = nilai
        .into_iter()
        .zip(kelas)
        .filter(|(n, _)| *n > 0)
        .map(|(n, k)| {
            let panjang = n as f64 / jumlah * keliling;
            let geser = -mulai;
            mulai += panjang;
            view! {
                <circle
                    class=k
                    r=R
                    stroke-dasharray=format!("{:.2} {keliling:.2}", (panjang - 2.0).max(1.0))
                    stroke-dashoffset=format!("{geser:.2}")
                />
            }
        })
        .collect_view();
    view! {
        <svg class="donat" viewBox="-60 -60 120 120" aria-hidden="true">
            <g transform="rotate(-90)">{busur}</g>
            <text class="besar" y="4" text-anchor="middle">{tengah}</text>
            <text class="kecil" y="21" text-anchor="middle">{bawah}</text>
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::langkah;

    #[test]
    fn langkah_sumbu_bulat() {
        assert_eq!(langkah(95_000_000), 50_000_000);
        assert_eq!(langkah(28_000_000), 10_000_000);
        assert_eq!(langkah(12_000_000), 5_000_000);
        assert_eq!(langkah(3_000_000), 1_000_000);
    }
}
