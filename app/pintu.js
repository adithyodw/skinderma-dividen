// Penjaga situs: tanpa kata sandi yang benar, tidak ada berkas data yang dikirim.
//
// Repo ini publik, jadi kata sandinya tidak ditulis di sini. Yang disimpan hanya
// KODE, hasil scrypt dengan garam dari angka laporan (rahasia, ada di DATA_DIVIDEN).
// Tanpa angka itu, KODE tidak bisa dipakai untuk menebak kata sandi.
import { createHash, createHmac, scryptSync, timingSafeEqual } from "node:crypto";

const KUKI = "__Host-sesi";
const UMUR = 30 * 24 * 60 * 60; // detik
const LAPORAN_GARAM = 34; // bulan pertama saja, jadi bulan baru tidak mengubah KODE

// Dipakai halaman masuk dan pemasangan ke layar utama. Tidak berisi data investor.
const TERBUKA = new Set([
  "/manifest.webmanifest",
  "/ikon-180.png",
  "/ikon-192.png",
  "/ikon-512.png",
  "/fonts/funnel.woff2",
]);

function garam(teks) {
  const laporan = JSON.parse(teks).laporan.slice(0, LAPORAN_GARAM);
  const angka = laporan.map((l) => [l.bulan, l.pendapatan, l.noi, l.manager_fee, l.dividen]);
  return createHash("sha256").update(JSON.stringify(angka)).digest();
}

const acak = (sandi, g) => scryptSync(sandi, g, 32, { N: 2 ** 15, r: 8, p: 1, maxmem: 2 ** 26 });
const sama = (a, b) => a.length === b.length && timingSafeEqual(a, b);

export const buatKode = (sandi, teks) => acak(sandi, garam(teks)).toString("hex");

export function buatPintu({ data, kode, jeda = 1000 }) {
  if (!data) return () => halaman(503, "Situs belum siap: data belum dipasang.");
  const g = garam(data);
  const kunci = createHmac("sha256", g).update(`sesi:${kode}`).digest();
  const tanda = (batas) => createHmac("sha256", kunci).update(String(batas)).digest("hex");

  function sudahMasuk(permintaan) {
    const isi = (permintaan.headers.get("cookie") ?? "")
      .split(/;\s*/)
      .find((k) => k.startsWith(`${KUKI}=`));
    const [batas, ttd] = isi?.slice(KUKI.length + 1).split(".") ?? [];
    if (!/^\d+$/.test(batas ?? "") || !ttd) return false;
    return Number(batas) > Date.now() / 1000 && sama(Buffer.from(ttd), Buffer.from(tanda(batas)));
  }

  return async function pintu(permintaan) {
    const { pathname } = new URL(permintaan.url);

    if (pathname === "/masuk" && permintaan.method === "POST") {
      const sandi = new URLSearchParams(await permintaan.text()).get("sandi")?.trim() ?? "";
      if (sandi.length <= 200 && sama(acak(sandi, g), Buffer.from(kode, "hex"))) {
        const batas = Math.floor(Date.now() / 1000) + UMUR;
        return new Response(null, {
          status: 303,
          headers: {
            location: "/",
            "cache-control": "no-store",
            "set-cookie": `${KUKI}=${batas}.${tanda(batas)}; Path=/; Max-Age=${UMUR}; HttpOnly; Secure; SameSite=Lax`,
          },
        });
      }
      await new Promise((r) => setTimeout(r, jeda)); // memperlambat tebakan beruntun
      return halaman(401, "Kata sandi salah. Coba lagi.");
    }

    if (TERBUKA.has(pathname) || sudahMasuk(permintaan)) return undefined; // teruskan
    return halaman(401);
  };
}

function halaman(status, pesan = "") {
  const form = status === 503 ? "" : `<form method="post" action="/masuk">
<label for="sandi">Kata sandi</label>
<input id="sandi" name="sandi" type="password" autocomplete="current-password" required autofocus${pesan ? ' aria-invalid="true" aria-describedby="pesan"' : ""}>
<button>Masuk</button>
</form>`;
  const html = `<!doctype html><html lang="id"><head><meta charset="utf-8"><title>Masuk</title>
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta name="robots" content="noindex, nofollow">
<link rel="manifest" href="/manifest.webmanifest"><link rel="icon" href="/ikon-192.png"><link rel="apple-touch-icon" href="/ikon-180.png">
<style>
@font-face{font-family:"Funnel Display";src:url("/fonts/funnel.woff2") format("woff2");font-weight:300 800;font-display:swap}
:root{color-scheme:light dark;--latar:#fff;--kartu:#f2f2f4;--garis:#8b8993;--teks:#0c0b10;--teks-2:#5f5d68;--aksen:#6a45f5;--salah:#8a3d08}
@media(prefers-color-scheme:dark){:root{--latar:#121116;--kartu:#1d1c22;--garis:#777583;--teks:#f5f4f8;--teks-2:#aaa8b5;--salah:#ffb88a}}
*{box-sizing:border-box;margin:0}
body{min-height:100dvh;display:grid;place-items:center;padding:24px 20px;font:400 16px/1.45 "Funnel Display",system-ui,sans-serif;color:var(--teks);background:var(--latar)}
main{width:100%;max-width:350px}
img{display:block;width:56px;height:56px;border-radius:14px;margin-bottom:20px}
h1{font-size:26px;font-weight:600;line-height:1.2}
.ket{color:var(--teks-2);margin:4px 0 24px}
label{display:block;font-weight:500;margin-bottom:6px}
input,button{width:100%;height:52px;border-radius:12px;font:inherit}
input{padding:0 14px;color:inherit;background:var(--kartu);border:1px solid var(--garis)}
button{margin-top:12px;border:0;background:var(--aksen);color:#fff;font-weight:600;cursor:pointer}
:focus-visible{outline:2px solid var(--aksen);outline-offset:2px}
#pesan{color:var(--salah);margin-bottom:16px;font-weight:500}
</style></head><body><main>
<img src="/ikon-192.png" alt=""><h1>Dividen investor</h1><p class="ket">Masuk untuk melihat rekap.</p>
${pesan ? `<p id="pesan" role="alert">${pesan}</p>` : ""}${form}
</main></body></html>`;
  return new Response(html, {
    status,
    headers: {
      "content-type": "text/html; charset=utf-8",
      "cache-control": "no-store",
      "x-robots-tag": "noindex, nofollow",
      "referrer-policy": "same-origin",
      "content-security-policy":
        "default-src 'self'; style-src 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
    },
  });
}
