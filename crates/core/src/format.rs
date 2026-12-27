//! Penulisan angka gaya Indonesia: titik untuk ribuan, koma untuk desimal.

fn ribuan(n: u64) -> String {
    let angka = n.to_string();
    let mut hasil = String::with_capacity(angka.len() + angka.len() / 3);
    for (i, c) in angka.chars().enumerate() {
        if i > 0 && (angka.len() - i).is_multiple_of(3) {
            hasil.push('.');
        }
        hasil.push(c);
    }
    hasil
}

fn tanda(n: i64) -> &'static str {
    if n < 0 { "−" } else { "" }
}

/// `Rp123.456.789`
pub fn rupiah(n: i64) -> String {
    format!("{}Rp{}", tanda(n), ribuan(n.unsigned_abs()))
}

/// Angka dalam juta dengan satu desimal: `123,5`
pub fn juta(n: i64) -> String {
    let persepuluh = (n.unsigned_abs() + 50_000) / 100_000;
    let t = if persepuluh == 0 { "" } else { tanda(n) };
    let (bulat, desimal) = (persepuluh / 10, persepuluh % 10);
    if desimal == 0 {
        format!("{t}{}", ribuan(bulat))
    } else {
        format!("{t}{},{desimal}", ribuan(bulat))
    }
}

/// `Rp123,5 jt`
pub fn rupiah_juta(n: i64) -> String {
    let j = juta(n);
    match j.strip_prefix('−') {
        Some(sisa) => format!("−Rp{sisa} jt"),
        None => format!("Rp{j} jt"),
    }
}

/// Persentase `bagian / utuh` dengan `desimal` angka di belakang koma.
pub fn persen(bagian: i64, utuh: i64, desimal: u32) -> String {
    let skala = 10i128.pow(desimal);
    let utuh = i128::from(utuh);
    let nilai = (i128::from(bagian) * 100 * skala + utuh / 2).div_euclid(utuh);
    let (bulat, pecah) = (nilai / skala, nilai % skala);
    if pecah == 0 {
        format!("{bulat}%")
    } else {
        format!("{bulat},{pecah:0lebar$}%", lebar = desimal as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menulis_rupiah() {
        assert_eq!(rupiah(0), "Rp0");
        assert_eq!(rupiah(123_456_789), "Rp123.456.789");
        assert_eq!(rupiah(-10_123_456), "−Rp10.123.456");
        assert_eq!(rupiah_juta(1_234_567_890), "Rp1.234,6 jt");
        assert_eq!(rupiah_juta(42_000_000), "Rp42 jt");
        assert_eq!(rupiah_juta(-312_345), "−Rp0,3 jt");
    }

    #[test]
    fn menulis_persen() {
        assert_eq!(persen(125, 1000, 1), "12,5%");
        assert_eq!(persen(400, 1000, 1), "40%");
        assert_eq!(persen(620, 500, 0), "124%");
        assert_eq!(persen(2, 3, 2), "66,67%");
        assert_eq!(persen(1, 9, 2), "11,11%");
    }
}
