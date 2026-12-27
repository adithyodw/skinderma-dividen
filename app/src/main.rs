mod detail;
mod grafik;
mod halaman;
mod rute;

use dividen_core::{CABANG, CONTOH, Investor, KLINIK, bulan_terakhir};
use leptos::{ev, html, prelude::*};
use rute::{Detail, Rute, Tab, tautan};
use wasm_bindgen::JsCast;

fn hash_kini() -> String {
    window().location().hash().unwrap_or_default()
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let (rute, set_rute) = signal(Rute::dari_hash(&hash_kini()));
    let pendengar = window_event_listener(ev::hashchange, move |_| {
        set_rute.set(Rute::dari_hash(&hash_kini()));
    });
    on_cleanup(move || pendengar.remove());

    let tab = Memo::new(move |_| rute.get().tab);
    Effect::new(move |lama: Option<Tab>| {
        let kini = tab.get();
        if lama.is_some_and(|l| l != kini) {
            window().scroll_to_with_x_and_y(0.0, 0.0);
        }
        kini
    });

    // Saringan investor di Beranda. Disimpan di sini supaya tidak hilang saat pindah tab.
    let saringan = RwSignal::new(None::<Investor>);

    view! {
        <header class="merek">
            <svg class="logo" viewBox="0 0 40 40" aria-hidden="true">
                <rect width="40" height="40" rx="6"/>
                <path d="M20.8 12a8 8 0 0 1 7.2 7.4M27.8 21.6a8 8 0 0 1-4 5.5M21.4 28A8 8 0 1 1 18.6 12"/>
            </svg>
            <h1>{KLINIK}<small>{CABANG}</small></h1>
            <span class="cap">"s.d. "{bulan_terakhir().pendek()}</span>
        </header>
        {CONTOH.then(|| view! { <p class="contoh">"Ini data contoh. Semua nama dan angkanya karangan."</p> })}
        <main class="layar">
            {move || match tab.get() {
                Tab::Beranda => halaman::beranda(saringan).into_any(),
                Tab::Investor => halaman::daftar_investor().into_any(),
                Tab::Bulanan => halaman::bulanan().into_any(),
                Tab::Info => halaman::info().into_any(),
            }}
        </main>
        <Navigasi tab/>
        <Lembar rute/>
    }
}

#[component]
fn Navigasi(tab: Memo<Tab>) -> impl IntoView {
    let butir = move |t: Tab| {
        view! {
            <a href=tautan(t, None) aria-current=move || (tab.get() == t).then_some("page")>
                <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d=ikon(t)/>
                </svg>
                <span>{t.nama()}</span>
            </a>
        }
    };
    let terakhir = bulan_terakhir();
    view! {
        <nav class="nav" aria-label="Menu utama">
            <div>
                {butir(Tab::Beranda)}
                {butir(Tab::Investor)}
                <a
                    class="tengah"
                    href=move || tautan(tab.get(), Some(Detail::Bulan(terakhir)))
                    aria-label=format!("Laporan terakhir, {}", terakhir.panjang())
                >
                    <svg viewBox="0 0 24 24" aria-hidden="true">
                        <path d="M5 19.5h14M7 16v-4M12 16V5M17 16V9"/>
                    </svg>
                </a>
                {butir(Tab::Bulanan)}
                {butir(Tab::Info)}
            </div>
        </nav>
    }
}

fn ikon(t: Tab) -> &'static str {
    match t {
        Tab::Beranda => "M4 10.5 12 4l8 6.5V19a1 1 0 0 1-1 1h-4.5v-5.5h-5V20H5a1 1 0 0 1-1-1z",
        Tab::Investor => {
            "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7M2.5 20c0-3.6 2.9-6 6.5-6s6.5 2.4 6.5 6M16 4.4a3.5 3.5 0 0 1 0 6.2M18 14.6c2.1.8 3.5 2.7 3.5 5.4"
        }
        Tab::Bulanan => {
            "M5 6h14a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1M4 11h16M8.5 3.5V8M15.5 3.5V8"
        }
        Tab::Info => "M12 20.5a8.5 8.5 0 1 0 0-17 8.5 8.5 0 0 0 0 17M12 11v5M12 7.8v.2",
    }
}

/// Lembar detail. Memakai `<dialog>` bawaan, jadi fokus terkunci di dalamnya
/// dan tombol Esc berfungsi.
#[component]
fn Lembar(rute: ReadSignal<Rute>) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    let detail = Memo::new(move |_| rute.get().detail);

    let tutup = move || {
        let tujuan = tautan(rute.get_untracked().tab, None);
        // `replace` supaya tombol kembali tidak membuka lembar ini lagi.
        let _ = window().location().replace(&tujuan);
    };

    Effect::new(move |_| {
        let Some(d) = dialog.get() else { return };
        if detail.get().is_some() {
            if !d.open() {
                let _ = d.show_modal();
            }
            d.set_scroll_top(0);
        } else if d.open() {
            d.close();
        }
    });

    view! {
        <dialog
            node_ref=dialog
            class="lembar"
            aria-labelledby="judul-lembar"
            on:cancel=move |e: web_sys::Event| {
                e.prevent_default();
                tutup();
            }
            on:click=move |e| {
                // Klik di latar mengenai elemen dialog itu sendiri.
                let latar = e
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|t| t.tag_name() == "DIALOG");
                if latar {
                    tutup();
                }
            }
        >
            <div class="lembar-isi">
                <button class="tutup" aria-label="Tutup" on:click=move |_| tutup()>
                    <svg viewBox="0 0 24 24" aria-hidden="true">
                        <path d="M6 6l12 12M18 6 6 18"/>
                    </svg>
                </button>
                {move || detail.get().map(|d| detail::isi(d, rute.get_untracked().tab))}
            </div>
        </dialog>
    }
}
