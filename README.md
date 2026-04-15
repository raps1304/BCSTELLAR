# 🎬 Cinema Ticket Smart Contract

Smart contract berbasis **Soroban (Stellar)** untuk sistem pemesanan tiket bioskop secara on-chain. Kontrak ini memungkinkan pengguna untuk memesan tiket, melihat daftar pesanan, dan membatalkan tiket dengan validasi kursi otomatis.

---

## 🚀 Informasi Kontrak
* **Contract ID:** `CDP4WB2AJZ5LV5YX7B7Q4CUFIP2CRM6TMPG7TP7YGCDWSYAZ7TUZUTAU`
* **Network:** Stellar Testnet
* **SDK:** Soroban SDK v20+

---

## 🛠️ Fitur Utama
1.  **Book Ticket**: Memesan tiket dengan pengecekan kursi. Jika kursi (seat) sudah ada di blockchain, transaksi akan gagal untuk menghindari pemesanan ganda.
2.  **Get All Tickets**: Menampilkan seluruh daftar tiket yang aktif di dalam storage blockchain.
3.  **Cancel Ticket**: Menghapus data tiket secara permanen berdasarkan ID tiket (u64).
4.  **On-Chain Storage**: Menggunakan fitur `instance storage` untuk efisiensi data tiket.

---

## 📄 Skema Data
Kontrak ini menggunakan struktur data berikut:

| Field | Tipe Data | Deskripsi |
| :--- | :--- | :--- |
| `id` | `u64` | ID Unik yang dihasilkan secara acak (PRNG) |
| `movie_title` | `String` | Nama film yang dipesan |
| `seat` | `String` | Nomor kursi (contoh: "A1", "B10") |
| `price` | `u32` | Harga tiket dalam satuan angka |

---

## 📑 Panduan Fungsi (API)

### `book_ticket(movie_title, seat, price)`
* **Fungsi**: Menambahkan tiket baru ke blockchain.
* **Input**: `movie_title` (String), `seat` (String), `price` (u32).
* **Return**: Pesan sukses atau error jika kursi sudah terisi.

### `get_all_tickets()`
* **Fungsi**: Mengambil semua data tiket yang tersimpan.
* **Return**: `Vec<Ticket>` (List objek tiket).

### `cancel_ticket(id)`
* **Fungsi**: Membatalkan pesanan berdasarkan ID.
* **Input**: `id` (u64).
* **Return**: Pesan konfirmasi pembatalan.

---

## 💻 Pengembangan Lokal

### 1. Build Proyek
```bash
soroban contract build