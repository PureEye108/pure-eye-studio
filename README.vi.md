<p align="center"><img src="docs/img/icon.png" width="130" alt=""></p>
<h1 align="center">Pure Eye Studio</h1>
<p align="center">Xem ảnh, chọn ảnh đẹp nhất, chỉnh tệp RAW và hoàn thiện chi tiết. Một phần mềm miễn phí, có AI chạy ngay trên máy của bạn.<br><a href="https://github.com/PureEye108/pure-eye-studio/releases/latest"><b>Tải về cho Windows, Mac và Linux</b></a> · <a href="#pure-eye-viewer">Bản nhỏ: Pure Eye Viewer</a> · <a href="https://pureeye.art/software/pure-eye-studio-vi">Trang web và video</a> · <a href="README.md">English</a></p>

![Bách thanh trong phần chỉnh RAW của Pure Eye Studio](docs/img/vi-raw.webp)

## Tải về

| | Pure Eye Studio | Pure Eye Viewer |
|---|---|---|
| Windows 10, 11 | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Studio-1.7.0-windows-x64.zip) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Viewer-1.7.0-windows-x64.zip) |
| Mac chip Apple (M1 trở lên) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Studio-1.7.0-mac-apple.zip) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Viewer-1.7.0-mac-apple.zip) |
| Mac chip Intel | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Studio-1.7.0-mac-intel.zip) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Viewer-1.7.0-mac-intel.zip) |
| Linux, PC (x64) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Studio-1.7.0-linux-x64.tar.gz) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Viewer-1.7.0-linux-x64.tar.gz) |
| Linux, ARM (arm64) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Studio-1.7.0-linux-arm64.tar.gz) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Viewer-1.7.0-linux-arm64.tar.gz) |

**Windows:** giải nén cả thư mục rồi mở phần mềm. **Mac:** mở tệp zip, kéo ứng dụng vào *Applications*; lần đầu bấm chuột phải và chọn *Open* (nếu máy vẫn chặn: *System Settings → Privacy & Security → Open Anyway*). **Linux:** giải nén, chạy `pure-eye-studio`; `add-to-menu.sh` đưa phần mềm vào menu.

## Năm bước

1. **Ảnh.** Xem nhanh cả thư mục. Phần mềm gọi tên chim trong ảnh và cho biết *chắc chắn* hay *có lẽ*. Có chấm sao, nhãn màu, từ khóa, tìm kiếm. Xem được cả video, kể cả video RAW.
2. **Chọn.** Từng con chim được phóng to, kèm một từ: *nét*, *hơi mềm* hoặc *mờ*. Ảnh chụp liên tiếp nằm chung một thư mục, có sao nghĩa là *đã chọn*. Có cả công cụ cho ảnh người: mắt, khuôn mặt, dáng giống nhau.
3. **Chỉnh ảnh RAW.** Ánh sáng, màu sắc, đường cong, từng màu, ống kính, cắt, xoay thẳng, kiểu màu và 50 kiểu phim. Vùng chọn tự tìm chủ thể, nền hoặc bầu trời. Khử nhiễu bằng AI cho cả ảnh, chỉ phần nền hoặc chỉ chủ thể. Chân dung: da, nếp nhăn, 22 kiểu trang điểm, dáng mặt và người, cho một khuôn mặt hoặc tất cả. Xóa vật thể bằng AI, mười hai kiểu ánh sáng và thời tiết, preset của Lightroom (.xmp, .lrtemplate) và bảng màu (.cube). Xuất ảnh lớn hơn đến 4 lần bằng AI.
4. **Chỉnh chi tiết.** Có sẵn một trình sửa ảnh đầy đủ, với menu, công cụ, lớp và mặt nạ quen thuộc như Photoshop. Phần này được làm từ mã nguồn mở của [PhotoCraft](https://github.com/storytold/photocraft). Ảnh mở ở 16 bit, các lớp được giữ trong tệp `.psd`, và kết quả hiện ở mọi bước. Việc nhỏ thì có *Sửa nhanh*.
5. **Bản đồ.** Mọi ảnh có địa điểm đều hiện trên bản đồ, không cần mạng cũng xem được.

![Chọn ảnh đẹp nhất](docs/img/vi-choose.webp)

![Cùng một chỗ ở ISO 10.000, trước và sau khi khử nhiễu bằng AI](docs/img/vi-noise.webp)

![Trình sửa ảnh đầy đủ trong bước 4](docs/img/vi-detail.webp)

## Trợ lý AI

Một bảng ở bên phải trong mọi bước (F8 để ẩn). Bảng cho biết AI làm được gì; bấm vào một gợi ý là xong. Hoặc viết điều bạn muốn, ví dụ *sáng hơn một chút, màu rực rỡ hơn*. Chọn mô hình ở trên cùng. Nếu máy chưa có AI, một lần bấm sẽ tải [Ollama](https://ollama.com) và mô hình hợp với máy (khoảng 3 đến 7 GB) vào thư mục của phần mềm. AI miễn phí và chạy trên máy của bạn. Bảng này còn có tin tức về chim bằng tiếng Việt.

## Pure Eye Viewer

![Pure Eye Viewer](docs/img/vi-viewer.webp)

Bản nhỏ, dành cho người chỉ muốn xem ảnh. Mở thư mục ngay lập tức, cả tệp RAW, gọi tên chim không cần mạng, so sánh ảnh, chấm sao, xem video. Không có trò chuyện, không có phần chỉnh sửa. Tên các loài vật khác là gói tải thêm trong phần mềm. [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/latest): tệp có tên bắt đầu bằng *Pure-Eye-Viewer*.

| | Pure Eye Viewer | Pure Eye Studio |
|---|---|---|
| Xem, so sánh, chấm sao, tìm kiếm, video | có | có |
| Tên chim, không cần mạng | có | có |
| Chọn ảnh nét nhất của một loạt | | có |
| Chỉnh RAW, 50 kiểu phim, khử nhiễu AI | | có |
| Trình sửa ảnh đầy đủ có lớp | | có |
| Bản đồ ảnh | có | có |
| Trợ lý AI | | có |

## Cài đặt

Windows 10 hoặc 11, 64 bit, bộ nhớ 8 GB; có card đồ họa thì phần AI nhanh hơn nhiều.

1. Tải tệp zip: *Pure-Eye-Studio* là bản đầy đủ, *Pure-Eye-Viewer* là bản nhỏ. **Giải nén cả thư mục** và để mọi thứ trong đó ở cạnh nhau.
2. Mở *Pure Eye Studio*. Bên trong có ba ảnh RAW để thử (*Trợ giúp → Ảnh mẫu để thử*).

Phần mềm chưa có chữ ký số. *Windows SmartScreen* có thể hiện cửa sổ màu xanh: bấm *More info*, rồi *Run anyway*. Trên một số máy mới, *Smart App Control* chặn mọi phần mềm chưa có chữ ký và không có nút để cho phép riêng một phần mềm. Chúng tôi đang chuẩn bị bản có chữ ký. Xin đừng tắt tính năng bảo vệ của máy chỉ vì phần mềm này.

## Nên biết

- Tệp RAW không bao giờ bị thay đổi. Phần chỉnh sửa được ghi vào tệp nhỏ bên cạnh ảnh.
- Lần khử nhiễu đầu tiên của mỗi ảnh mất khoảng mười giây với card đồ họa tốt, và vài phút nếu không có. Sau đó kết quả được giữ lại.
- Vùng chọn bầu trời có thể để lại viền sáng quanh cành cây nhỏ. Khi đó hãy giảm độ mạnh hoặc dùng vùng chọn khác.
- Tiếng Việt và tiếng Anh do người viết. Các ngôn ngữ khác do máy dịch, phần mới vẫn là tiếng Anh.
- Menu của trình sửa ảnh đầy đủ ở bước 4 hiện là tiếng Anh, chưa có tiếng Việt.
- Bản Windows đã thử trên máy thật. Bản Mac và Linux đã qua cùng bài kiểm tra tự động trên GitHub, nhưng chưa ai dùng lâu. Chưa có bản cho điện thoại.

## Riêng tư

Ảnh ở lại trên máy của bạn. Chỉ khi bạn đồng ý, phần sửa tên chim (hình cắt nhỏ của con chim, tên, nước và tháng) và nội dung lỗi mới được gửi cho tác giả. [Gửi gì và không gửi gì](https://birdnames.pureeye.art/privacy#vi).

## Giấy phép

Mã nguồn theo [giấy phép MIT](LICENSE). Các mô hình AI là tệp riêng với giấy phép riêng: BirdTrace là CC BY-NC 4.0, vì vậy **không được dùng bản tải có mô hình chim để kiếm tiền**; OSEA và một mô hình khử nhiễu là GPL-3.0. Xem [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Trình sửa ảnh đầy đủ ở bước 4 được làm từ mã nguồn của [PhotoCraft](https://github.com/storytold/photocraft) (MIT hoặc Apache-2.0), phần thay đổi nằm trong thư mục [details](details). Pure Eye Studio không phải sản phẩm của nhóm PhotoCraft.

Ảnh trên trang này và ba ảnh RAW mẫu © Phùng Quang Hưng. Ảnh mẫu chỉ để thử phần mềm; xin hỏi trước khi đăng lại.

Tác giả: Phùng Quang Hưng, nhiếp ảnh gia động vật hoang dã ở Đà Nẵng. [pureeye.art](https://pureeye.art)
