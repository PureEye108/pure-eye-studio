<p align="center"><img src="docs/img/icon.png" width="130" alt=""></p>
<h1 align="center">Pure Eye Studio</h1>
<p align="center">Xem ảnh, chọn ảnh đẹp nhất, chỉnh tệp RAW và hoàn thiện chi tiết. Một phần mềm miễn phí, có AI chạy ngay trên máy của bạn.<br><a href="https://github.com/PureEye108/pure-eye-studio/releases/latest"><b>Tải về cho Windows</b></a> · <a href="https://pureeye.art/software/pure-eye-studio-vi">Trang web và video</a> · <a href="README.md">English</a></p>

![Cú lợn trong phần chỉnh RAW của Pure Eye Studio](docs/img/vi-raw.webp)

## Bốn bước

1. **Ảnh.** Xem nhanh cả thư mục. Phần mềm gọi tên chim trong ảnh và cho biết *chắc chắn* hay *có lẽ*. Có chấm sao, nhãn màu, từ khóa, bản đồ, tìm kiếm.
2. **Chọn.** Từng con chim được phóng to, kèm một từ: *nét*, *hơi mềm* hoặc *mờ*. Ảnh chụp liên tiếp đứng cạnh nhau, một lần bấm là đánh dấu ảnh đẹp nhất của mỗi loạt.
3. **Chỉnh ảnh RAW.** Ánh sáng, màu sắc, đường cong, từng màu, ống kính, cắt, xoay thẳng, kiểu màu. Vùng chọn tự tìm chủ thể, nền hoặc bầu trời. Khử nhiễu bằng AI cho cả ảnh, chỉ phần nền hoặc chỉ chủ thể.
4. **Chỉnh chi tiết.** Lớp, mặt nạ, vùng chọn, cọ, xóa vết, đóng dấu, chữ, bộ lọc. Lưu được tệp Photoshop (`.psd`) có các lớp.

![Chọn ảnh đẹp nhất](docs/img/vi-choose.webp)

![Cùng một chỗ ở ISO 10.000, trước và sau khi khử nhiễu bằng AI](docs/img/vi-noise.webp)

![Các lớp trong phần chỉnh chi tiết](docs/img/vi-detail.webp)

## Trợ lý AI

Một bảng ở bên phải trong mọi bước (F8 để ẩn). Bảng cho biết AI làm được gì; bấm vào một gợi ý là xong. Hoặc viết điều bạn muốn, ví dụ *sáng hơn một chút, màu rực rỡ hơn*. Chọn mô hình ở trên cùng. Nếu máy chưa có AI, một lần bấm sẽ tải [Ollama](https://ollama.com) và mô hình hợp với máy (khoảng 3 đến 7 GB) vào thư mục của phần mềm. AI miễn phí và chạy trên máy của bạn. Bảng này còn có tin tức về chim bằng tiếng Việt.

## Cài đặt

Windows 10 hoặc 11, 64 bit, bộ nhớ 8 GB; có card đồ họa thì phần AI nhanh hơn nhiều.

1. Tải tệp zip. **Giải nén cả thư mục** và để mọi thứ trong đó ở cạnh nhau.
2. Mở *Pure Eye Studio*. Bên trong có ba ảnh RAW để thử (*Trợ giúp → Ảnh mẫu để thử*).

Phần mềm chưa có chữ ký số. *Windows SmartScreen* có thể hiện cửa sổ màu xanh: bấm *More info*, rồi *Run anyway*. Trên một số máy mới, *Smart App Control* chặn mọi phần mềm chưa có chữ ký và không có nút để cho phép riêng một phần mềm. Chúng tôi đang chuẩn bị bản có chữ ký. Xin đừng tắt tính năng bảo vệ của máy chỉ vì phần mềm này.

## Nên biết

- Tệp RAW không bao giờ bị thay đổi. Phần chỉnh sửa được ghi vào tệp nhỏ bên cạnh ảnh.
- Lần khử nhiễu đầu tiên của mỗi ảnh mất khoảng mười giây với card đồ họa tốt, và vài phút nếu không có. Sau đó kết quả được giữ lại.
- Vùng chọn bầu trời có thể để lại viền sáng quanh cành cây nhỏ. Khi đó hãy giảm độ mạnh hoặc dùng vùng chọn khác.
- Tiếng Việt và tiếng Anh do người viết. Các ngôn ngữ khác do máy dịch, phần mới vẫn là tiếng Anh.
- Hiện chỉ có bản cho Windows.

## Riêng tư

Ảnh ở lại trên máy của bạn. Chỉ khi bạn đồng ý, phần sửa tên chim (hình cắt nhỏ của con chim, tên, nước và tháng) và nội dung lỗi mới được gửi cho tác giả. [Gửi gì và không gửi gì](https://birdnames.pureeye.art/privacy#vi).

## Giấy phép

Mã nguồn theo [giấy phép MIT](LICENSE). Các mô hình AI là tệp riêng với giấy phép riêng: BirdTrace là CC BY-NC 4.0, vì vậy **không được dùng bản tải có mô hình chim để kiếm tiền**; OSEA và một mô hình khử nhiễu là GPL-3.0. Xem [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

Ảnh trên trang này và ba ảnh RAW mẫu © Phùng Quang Hưng. Ảnh mẫu chỉ để thử phần mềm; xin hỏi trước khi đăng lại.

Tác giả: Phùng Quang Hưng, nhiếp ảnh gia động vật hoang dã ở Đà Nẵng. [pureeye.art](https://pureeye.art)
