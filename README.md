<div align="center">

<a href="https://github.com/huangduong/cancut/actions/workflows/build-vi.yml"><img src="docs/gambar/logo-cancut.png" width="200" alt="CanCut logo"></a>

# CanCut (Bản Việt hóa)

**Trình dựng video miễn phí, mã nguồn mở cho Windows và Android, viết bằng Rust.**<br>
Không watermark. Không cần tài khoản. Dữ liệu luôn ở trên thiết bị của bạn.

[📦 Tải về](#-tải-về) • [⚡ Điểm nổi bật](#-điểm-nổi-bật) • [✨ Giao diện](#-giao-diện) • [📋 Tính năng](#-tính-năng) • [🧵 Cách hoạt động](#-cách-hoạt-động) • [❓ Câu hỏi thường gặp](#-câu-hỏi-thường-gặp) • [💬 Discord gốc](https://discord.gg/YfVKhVfu3c) • [💖 Ủng hộ tác giả gốc](https://thumanggors.github.io/cancut/donate/)

<a href="https://github.com/huangduong/cancut/actions/workflows/build-vi.yml"><img src="https://img.shields.io/github/actions/workflow/status/huangduong/cancut/build-vi.yml?branch=vi&label=build%20windows%20(vi)" alt="build windows vi"></a> <a href="https://github.com/thumanggors/cancut/releases/latest"><img src="https://img.shields.io/github/v/release/thumanggors/cancut?label=upstream&color=5865F2" alt="upstream release"></a> <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-2024_edition-F46623?&logo=rust&logoColor=white" alt="rust"></a> <a href="https://github.com/emilk/egui"><img src="https://img.shields.io/badge/ui-egui_%2F_wgpu-E83E8C?" alt="egui and wgpu"></a> <a href="https://github.com/huangduong/cancut/actions/workflows/build-vi.yml"><img src="https://img.shields.io/badge/platform-Windows_(VI)_%7C_Android-0969DA?" alt="Windows and Android"></a> <a href="LICENSE"><img src="https://img.shields.io/github/license/thumanggors/cancut?label=license&color=D73A49" alt="license"></a> <a href="https://ffmpeg.org"><img src="https://img.shields.io/badge/media-FFmpeg-007808?&logo=ffmpeg&logoColor=white" alt="FFmpeg"></a> <a href="https://github.com/ggml-org/whisper.cpp"><img src="https://img.shields.io/badge/speech-whisper.cpp-6E40C9?" alt="whisper.cpp"></a>

**Tiếng Việt** • [English](README.en.md) • [Bahasa Indonesia](README.id.md)

</div>

<img src="docs/gambar/pita.png" width="100%" alt="">

> [!IMPORTANT]
> **Đây là bản fork Việt hóa (PC/Windows)** từ dự án gốc [`thumanggors/cancut`](https://github.com/thumanggors/cancut) trên nền **`v0.5.4`** (nhánh `vi`).
> - Giao diện (UI), menu, dialog, tooltip, AI Agent/con trỏ, vòng màu nâng cao, Gemini TTS, trích phụ đề MKV và thông báo lỗi đã được Việt hóa (**3.377 chuỗi** trong [`vi_map.json`](vi_map.json)).
> - Tùy biến bổ sung trên bản PC: **TinyASR** (mặc định Tiếng Việt, song song với Whisper), **`Enter` tách / `Shift+Enter` xuống dòng / `Backspace` gộp + tự cuộn phụ đề**, **Tìm & thay thế hàng loạt** (hỗ trợ tiếng Việt không phân biệt hoa/thường), **kéo mép clip đang chọn dù timeline thu nhỏ**, và ẩn Đăng nhập Google/Đám mây.
> - Workflow [`build-vi.yml`](.github/workflows/build-vi.yml) tự build **bộ cài Windows (`.exe`)** và đăng trực tiếp lên mục [**Releases**](https://github.com/huangduong/cancut/releases).

## ⚡ Điểm nổi bật

<img src="docs/gambar/demo-agent.gif" width="100%" alt="AI agent của CanCut thêm keyframe, chuyển cảnh và văn bản trực tiếp trên timeline">

Mô tả ý tưởng cho AI agent và xem nó tự dựng video. Trong dự án thực tế này, nó đã sắp xếp 58 bức ảnh thành video dài 3 phút, sau đó thêm 116 keyframe, 11 hiệu ứng chuyển cảnh và 63 clip văn bản.

<sub>Con trỏ hiển thị có trong bản [0.5.4 beta](https://github.com/thumanggors/cancut/releases/tag/v0.5.4-beta3) của repo gốc. Video đã được tua nhanh và làm mờ ảnh/tên vì quyền riêng tư.</sub>

<img src="docs/gambar/demo-filter.gif" width="100%" alt="Chuyển đổi bộ lọc trực tiếp khi video đang phát">

Đổi bộ lọc ngay khi video đang phát. Màn hình xem trước và bản xuất dùng chung một engine render, nên bạn thấy gì thì xuất ra đúng như vậy.

<div align="center">

<img src="docs/gambar/feature-1.png" width="49%" alt="Bảng hiệu ứng: 120 hiệu ứng, 118 bộ lọc và 106 chuyển cảnh">&nbsp;<img src="docs/gambar/feature-2.png" width="49%" alt="Kiểu phụ đề: tạo phụ đề trực tiếp trên máy với 52 kiểu dáng">
<img src="docs/gambar/feature-3.png" width="49%" alt="Bảng AI agent: nhập ý tưởng để AI dựng bản nháp video">&nbsp;<img src="docs/gambar/feature-4.png" width="49%" alt="Bảng nhạc: 72 bản nhạc và 71 hiệu ứng âm thanh tạo bằng code">

</div>

- 🔒 **Tệp luôn ở trên máy bạn.** Phụ đề tự động, xóa nền và tự động căn khung đều chạy cục bộ.
- 🚫 **Không watermark, không cần đăng nhập.** Mọi tính năng chỉnh sửa hoạt động không cần tài khoản.
- 🤖 **Tự dùng AI của bạn.** Hỗ trợ Claude, OpenAI, Gemini, OpenRouter hoặc server cục bộ; bạn toàn quyền quyết định dữ liệu nào được phép gửi đi.
- 🦀 **Một codebase Rust duy nhất** cho cả Windows và Android.

## ✨ Giao diện

<sub>Ảnh minh họa từ dự án gốc (bản tiếng Indonesia); trên nhánh `vi` toàn bộ nút, menu và thông báo đã được Việt hóa.</sub>

| Trang chủ | Chữ động và phụ đề |
|:---:|:---:|
| <img src="docs/gambar/layar-beranda.png" width="100%" alt="Trang chủ"> | <img src="docs/gambar/layar-teks.png" width="100%" alt="Chữ động và phụ đề"> |
| **Vòng màu (Color wheels)** | **AI agent** |
| <img src="docs/gambar/layar-warna.png" width="100%" alt="Vòng màu"> | <img src="docs/gambar/layar-agent.png" width="100%" alt="AI agent"> |

| Trang chủ | Timeline | Hiệu ứng | Phòng thí nghiệm AI |
|:---:|:---:|:---:|:---:|
| <img src="docs/gambar/hp-beranda.png" width="100%" alt="Trang chủ"> | <img src="docs/gambar/hp-timeline.png" width="100%" alt="Timeline"> | <img src="docs/gambar/hp-efek.png" width="100%" alt="Hiệu ứng"> | <img src="docs/gambar/lab-ai-android.png" width="100%" alt="Phòng thí nghiệm AI"> |

<img src="docs/gambar/pita.png" width="100%" alt="">

## 📦 Tải về

| Nền tảng | Tệp | Yêu cầu |
|---|---|---|
| 🪟 **Windows (Bản Việt hóa)** | Vào tab [**Actions → Build CanCut VI**](https://github.com/huangduong/cancut/actions/workflows/build-vi.yml), mở lượt build xanh mới nhất và tải Artifact `cancut-vi-windows` (`CanCut-Setup-*.exe`) | Windows 64-bit |
| 🤖 Android (Bản gốc) | [`.apk` từ repo gốc](https://github.com/thumanggors/cancut/releases/latest) *(giao diện tiếng Indonesia)* | Android 10 trở lên, arm64 |

1. Giải nén file artifact (nếu tải từ GitHub Actions), chạy file cài đặt `.exe` và mở CanCut.
2. Nhấn **Tạo dự án** (trên điện thoại: **Video mới**) và thêm video.
3. Cắt ghép trên timeline, sau đó nhấn **Xuất**.

**Không mở được ứng dụng?** Nếu liên quan đến lỗi gốc hãy [báo lỗi ở repo gốc](https://github.com/thumanggors/cancut/issues) kèm cấu hình máy và phiên bản Windows/Android; nếu liên quan đến lỗi dịch thuật hoặc build Windows VI hãy mở issue tại [bản fork này](https://github.com/huangduong/cancut/issues).

## 📋 Tính năng

| | |
|---|---|
| ✂️ **Chỉnh sửa** | Timeline đa track, đường cong tốc độ, keyframe, theo dõi đối tượng, chỉnh sửa theo kịch bản |
| 🎨 **Màu sắc & hình ảnh** | 120 hiệu ứng, 118 bộ lọc, 106 chuyển cảnh, vòng màu, HSL, đường cong, LUT `.cube` |
| 💬 **Phụ đề** | Nhận diện giọng nói ngay trên máy, 52 kiểu phụ đề, nhập/xuất SRT |
| 🧍 **Con người** | Xóa nền không cần phông xanh, làm đẹp khuôn mặt, tự động căn khung |
| 🎵 **Âm thanh** | 72 bản nhạc, 71 hiệu ứng âm thanh, ghi âm giọng nói, chuyển văn bản thành giọng nói (TTS) |
| 🤖 **AI agent** | Mô tả video và để AI bạn chọn tự dựng bản cắt đầu tiên |
| 📤 **Xuất video** | Từ 480p đến 8K, định dạng MP4 hoặc MOV, codec H.264 hoặc HEVC |

**Chưa có ở dự án gốc:** bản build chính thức cho macOS, Linux và iOS (đã có PR đề xuất cho [macOS](https://github.com/thumanggors/cancut/pull/6) và [Linux](https://github.com/thumanggors/cancut/pull/23)), đăng nhập Google và đồng bộ đám mây trong bản phát hành chính thức, làm việc nhóm và tạo ảnh/video bằng AI.

## 🧵 Cách hoạt động

Giao diện dùng [egui](https://github.com/emilk/egui). Hiệu ứng, bộ lọc và chuyển cảnh được xử lý trên GPU qua [wgpu](https://wgpu.rs), dùng chung compositor cho cả xem trước và xuất video. FFmpeg chạy như tiến trình riêng để giải mã/mã hóa, còn whisper.cpp đảm nhận nhận diện giọng nói.

### Tái sử dụng bản dịch khi repo gốc cập nhật
Tệp [`vi_map.json`](vi_map.json) lưu toàn bộ cặp `{ "file", "id", "vi" }` tương ứng với chuỗi tiếng Indonesia gốc và chuỗi tiếng Việt đã dịch để dễ đối chiếu và áp dụng lại khi đồng bộ với `thumanggors/cancut`.

## ❓ Câu hỏi thường gặp

<details>
<summary><b>Phần mềm có thật sự miễn phí không?</b></summary>

<br>

Có. Mã nguồn mở theo giấy phép GPL-3.0 và video xuất ra hoàn toàn không có watermark.

</details>

<details>
<summary><b>Video của tôi có bị tải lên mạng không?</b></summary>

<br>

Không. Mọi thao tác chỉnh sửa và xuất video đều chạy trên máy của bạn. AI agent là tùy chọn và chỉ gửi những gì bạn cho phép tới dịch vụ AI do bạn tự chọn.

</details>

<details>
<summary><b>Vì sao Windows hoặc Android hiện cảnh báo?</b></summary>

<br>

Bộ cài Windows chưa có chứng chỉ ký số của nhà phát hành nên Windows SmartScreen có thể cảnh báo. Android hỏi quyền vì ứng dụng được cài ngoài Play Store. Chỉ tải CanCut từ trang chính thức hoặc GitHub Actions của repo này.

</details>

<details>
<summary><b>Tên "CanCut" có nghĩa là gì?</b></summary>

<br>

<i>Cancut</i> trong tiếng Indonesia nghĩa là đồ lót, và tình cờ kết thúc bằng chữ "cut" (cắt ghép).

</details>

<details>
<summary><b>CanCut có liên quan gì đến CapCut không?</b></summary>

<br>

Không. CanCut là dự án độc lập và không liên quan đến CapCut hay ByteDance.

</details>

## 💬 Cộng đồng

Tham gia cộng đồng của dự án gốc trên [Discord](https://discord.gg/YfVKhVfu3c). Đóng góp sửa lỗi và tính năng gốc xem tại [CONTRIBUTING.md](CONTRIBUTING.md).

## 💖 Ủng hộ tác giả gốc

CanCut miễn phí, không quảng cáo và không có bản trả phí. Nếu phần mềm hữu ích cho bạn, hãy cân nhắc ủng hộ tác giả gốc hoặc tặng một ngôi sao cho repo [`thumanggors/cancut`](https://github.com/thumanggors/cancut).

<a href="https://thumanggors.github.io/cancut/donate/"><img src="docs/gambar/donate.png" width="300" alt="Ủng hộ CanCut"></a>

<a href="https://star-history.com/#thumanggors/cancut&Date"><img src="https://api.star-history.com/svg?repos=thumanggors/cancut&type=Date" width="620" alt="Lịch sử sao của CanCut"></a>

<img src="docs/gambar/pita.png" width="100%" alt="">

Mã nguồn CanCut được cấp phép theo [GPL-3.0](LICENSE), © 2026 Vexana Digital (các phiên bản đến 0.5.2 phát hành theo MIT). Các thành phần đi kèm giữ nguyên giấy phép riêng, bao gồm FFmpeg (GPL); xem [LISENSI.md](LISENSI.md).
