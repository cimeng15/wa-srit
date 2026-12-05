# RAM Smoke Test — Wa-Srit! vs Browser

Alat: Task Manager > tab Details, kolom "Memory (active)".

1. Bersihkan: tutup semua window. Catat baseline RAM.
2. Buka Edge/Chrome -> https://web.whatsapp.com, login, tunggu 60 detik,
   catat total RAM semua proses browser terkait (jumlahkan semua child process
   tab tersebut, atau catat delta RAM sebelum/sesudah).
3. Tutup browser. Jalankan Wa-Srit!, login akun yang sama, tunggu 60 detik,
   catat RAM proses "Wa-Srit!.exe" + proses "msedpwebview2" terkait.
4. Ekspektasi: Wa-Srit! total < 60% dari browser path. Jika tidak, catat angka.

Hasil pengukuran:
- Browser: ____ MB
- Wa-Srit!: ____ MB

Catatan optimasi RAM (v0.2.0):
- **Single instance**: menjalankan app kedua hanya memfokuskan instance pertama,
  tidak pernah ada >1 proses app + webview.
- **Privacy Blur dihapus**: injeksi JS/CSS per-page-load dihilangkan.
- `dragDropEnabled: false`: handler drag-drop internal Tauri dimatikan sehingga
  WebView2 menyerahkan file drop secara native ke WhatsApp Web (fitur kirim file
  via drag & drop + mengurangi overhead hook di webview).
- Tombol X = hide ke tray (bukan destroy) → memori webview dipertahankan
  untuk notifikasi, dan window tidak pernah dibuat ulang.
