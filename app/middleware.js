import { buatPintu } from "./pintu.js";

// Dari alat/kode-sandi.mjs. Ganti untuk mengganti kata sandi, semua orang lalu harus masuk lagi.
const KODE = "036f3475f96cc88187ef6569d6fd073bf0d2413ba0eac2ad0b66f6783449e88a";

export const config = { runtime: "nodejs" };

export default buatPintu({ data: process.env.DATA_DIVIDEN, kode: KODE });
