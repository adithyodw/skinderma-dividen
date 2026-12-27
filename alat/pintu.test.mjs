// node --test alat/    (memakai data contoh dan kata sandi karangan)
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { buatKode, buatPintu } from "../app/pintu.js";

const data = readFileSync(new URL("../data/contoh.json", import.meta.url), "utf8");
const pintu = buatPintu({ data, kode: buatKode("contoh-sandi", data), jeda: 0 });
const minta = (jalur, opsi) => pintu(new Request(`https://situs.test${jalur}`, opsi));
const masuk = (sandi) => minta("/masuk", { method: "POST", body: new URLSearchParams({ sandi }) });

test("tanpa sesi semua berkas tertutup", async () => {
  for (const j of ["/", "/index.html", "/dividen-app-0123456789abcdef_bg.wasm", "/x.js", "/masuk", "//ikon-192.png", "/fonts/../index.html"])
    assert.equal((await minta(j)).status, 401, j);
});
test("ikon dan font tetap terbuka", async () => {
  assert.equal(await minta("/ikon-192.png"), undefined);
});
test("sandi salah atau kosong ditolak", async () => {
  for (const s of ["", "salah", "Contoh-sandi", "x".repeat(500)]) {
    const r = await masuk(s);
    assert.equal(r.status, 401);
    assert.equal(r.headers.get("set-cookie"), null);
  }
});
test("sandi benar membuka semua berkas, sesi palsu dan kedaluwarsa tidak", async () => {
  const r = await masuk("contoh-sandi");
  assert.equal(r.status, 303);
  const kuki = r.headers.get("set-cookie").split(";")[0];
  assert.equal(await minta("/a.wasm", { headers: { cookie: `a=b; ${kuki}` } }), undefined);
  const [nama, isi] = kuki.split("=");
  const [batas, ttd] = isi.split(".");
  for (const k of [`${+batas + 1}.${ttd}`, `1.${ttd}`, `${batas}.`, batas, ""])
    assert.equal((await minta("/a.wasm", { headers: { cookie: `${nama}=${k}` } })).status, 401, k);
});
test("tanpa data, situs tertutup", async () => {
  assert.equal((await buatPintu({ data: "", kode: "" })()).status, 503);
});
