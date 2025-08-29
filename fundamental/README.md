# Rust Fundamentals - Panduan Pemula

## 📖 Tentang Program Ini

Program ini adalah aplikasi interaktif yang dirancang untuk membantu pemula belajar konsep-konsep dasar bahasa pemrograman Rust. Program akan menampilkan menu dengan berbagai topik pembelajaran yang dapat dipilih sesuai keinginan.

## 🚀 Cara Menjalankan Program

1. Pastikan Rust sudah terinstall di komputer Anda
2. Buka terminal/command prompt
3. Navigasi ke folder project ini
4. Jalankan perintah:
   ```bash
   cargo run
   ```

## 📚 Topik yang Dipelajari

### 1. Variables and Data Types (Variabel dan Tipe Data)
**Apa yang dipelajari:**
- Perbedaan antara variabel yang bisa diubah (`mut`) dan tidak bisa diubah
- Berbagai tipe data dasar di Rust
- Tuple dan Array

**Konsep penting:**
- `let x = 5;` → variabel tidak bisa diubah (immutable)
- `let mut y = 10;` → variabel bisa diubah (mutable)
- Rust memiliki tipe data: integer (`i32`), float (`f64`), boolean (`bool`), string (`&str`)

### 2. Control Flow (Alur Kontrol)
**Apa yang dipelajari:**
- Kondisi `if/else`
- Perulangan `for` dan `while`
- Pattern matching dengan `match`

**Konsep penting:**
- `if` di Rust tidak memerlukan tanda kurung untuk kondisi
- `for i in 1..=5` → loop dari 1 sampai 5 (inklusif)
- `match` mirip dengan `switch` di bahasa lain tapi lebih powerful

### 3. Functions (Fungsi)
**Apa yang dipelajari:**
- Cara membuat dan memanggil fungsi
- Parameter dan return value
- Closure (fungsi anonim)

**Konsep penting:**
- `fn add_numbers(a: i32, b: i32) -> i32` → fungsi dengan parameter dan return type
- Rust bisa return nilai tanpa kata kunci `return` (implicit return)
- Closure: `|x: i32| x * x` → fungsi anonim

### 4. Ownership and Borrowing (Kepemilikan dan Peminjaman)
**Apa yang dipelajari:**
- Konsep ownership yang unik di Rust
- Borrowing dengan referensi (`&`)
- Mutable borrowing (`&mut`)

**Konsep penting:**
- Setiap nilai di Rust memiliki satu "owner"
- `.clone()` → membuat salinan data
- `&variable` → meminjam referensi (tidak mengambil ownership)
- `&mut variable` → meminjam referensi yang bisa diubah

### 5. Structs and Enums
**Apa yang dipelajari:**
- Membuat struktur data dengan `struct`
- Enumerasi dengan `enum`
- Pattern matching dengan enum

**Konsep penting:**
- `struct` → cara membuat tipe data custom
- `enum` → tipe data yang bisa memiliki beberapa variasi
- `Option<T>` → enum built-in untuk nilai yang mungkin ada atau tidak ada

## 🔍 Penjelasan Kode Utama

### Struktur Program

```rust
fn main() {
    loop {
        // Menampilkan menu
        // Membaca input pengguna
        // Menjalankan fungsi sesuai pilihan
    }
}
```

**Cara kerja:**
1. Program berjalan dalam loop tak terbatas
2. Menampilkan menu pilihan
3. Membaca input dari pengguna menggunakan `io::stdin()`
4. Menggunakan `match` untuk menentukan fungsi mana yang dijalankan
5. Loop berhenti ketika user memilih "6" (Exit)

### Input/Output

```rust
let mut input = String::new();
io::stdin().read_line(&mut input).expect("Failed to read input");
```

**Penjelasan:**
- `String::new()` → membuat string kosong baru
- `io::stdin().read_line()` → membaca input dari keyboard
- `&mut input` → memberikan referensi mutable ke string input
- `.expect()` → menangani error jika input gagal dibaca

### Pattern Matching

```rust
match input.trim() {
    "1" => variables_and_data_types(),
    "2" => control_flow(),
    // ...
    _ => println!("Invalid option!"),
}
```

**Penjelasan:**
- `input.trim()` → menghilangkan whitespace dari input
- Setiap pattern (`"1"`, `"2"`, dll.) akan menjalankan fungsi tertentu
- `_` → pattern catch-all untuk input yang tidak sesuai

## 💡 Tips untuk Pemula

1. **Mulai dari Variables and Data Types** → Pahami konsep dasar terlebih dahulu
2. **Eksperimen dengan kode** → Coba ubah nilai-nilai dan lihat hasilnya
3. **Perhatikan error messages** → Rust memberikan error message yang sangat informatif
4. **Ownership adalah kunci** → Konsep ini yang membuat Rust unik dan aman

## 🎯 Manfaat Belajar dengan Program Ini

- **Interaktif**: Tidak perlu menulis kode dari awal, cukup jalankan dan lihat hasilnya
- **Terstruktur**: Topik disusun dari yang paling dasar hingga konsep advanced
- **Hands-on**: Langsung melihat output dari setiap konsep yang dipelajari
- **Comprehensive**: Mencakup semua konsep fundamental Rust

## 📝 Langkah Selanjutnya

Setelah memahami semua konsep dalam program ini, Anda bisa lanjut belajar:
- Error handling dengan `Result<T, E>`
- Collections (Vector, HashMap, dll.)
- Traits dan Generics
- Module system
- Testing

Selamat belajar Rust! 🦀