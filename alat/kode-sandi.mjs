// Membuat KODE untuk app/middleware.js. Kata sandi diketik lewat stdin, tidak disimpan:
//   node alat/kode-sandi.mjs < berkas-sandi
import { readFileSync } from "node:fs";
import { buatKode } from "../app/pintu.js";

const data = readFileSync(new URL("../data/privat.json", import.meta.url), "utf8");
console.log(buatKode(readFileSync(0, "utf8").trim(), data));
