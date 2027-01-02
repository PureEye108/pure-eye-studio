<p align="center"><img src="docs/img/icon.png" width="130" alt=""></p>
<h1 align="center">Pure Eye Studio</h1>
<p align="center">Xem ảnh, chọn ảnh đẹp nhất, chỉnh tệp RAW và hoàn thiện chi tiết. Một phần mềm miễn phí, có AI chạy ngay trên máy của bạn.<br><a href="https://github.com/PureEye108/pure-eye-studio/releases/latest"><b>Tải về cho Windows, Mac và Linux</b></a> · <a href="#pure-eye-viewer">Bản nhỏ: Pure Eye Viewer</a> · <a href="https://pureeye.art/software/pure-eye-studio-vi">Trang web và video</a> · <a href="README.md">English</a></p>

![Bách thanh trong phần chỉnh RAW của Pure Eye Studio](docs/img/vi-raw.webp)

![Trước và sau, làm từ tệp RAW bằng ứng dụng](docs/img/before-after.webp)

*Ảnh chân dung: [Sơn FCA](https://www.facebook.com/Sonfca). Ảnh chim: Phùng Quang Hưng. Mỗi ảnh đều được làm từ tệp RAW bằng ứng dụng.*

## Tải về

**Trên Windows, cách dễ nhất là [Microsoft Store](https://apps.microsoft.com/detail/9N4FN9X8M9SQ)**: có chữ ký của Microsoft và tự cập nhật. Hoặc tải tệp:

| | Pure Eye Studio | Pure Eye Viewer |
|---|---|---|
| Windows 10, 11 | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Studio-1.8.0-windows-x64.zip) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Viewer-1.8.0-windows-x64.zip) |
| Mac chip Apple (M1 trở lên) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Studio-1.8.0-mac-apple.zip) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Viewer-1.8.0-mac-apple.zip) |
| Mac chip Intel | đang chuẩn bị | đang chuẩn bị |
| Linux, PC (x64) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Studio-1.8.0-linux-x64.tar.gz) | [Tải về](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Viewer-1.8.0-linux-x64.tar.gz) |
| Linux, ARM (arm64) | đang chuẩn bị | đang chuẩn bị |

**Windows:** giải nén cả thư mục rồi mở phần mềm. **Mac:** mở tệp zip, kéo ứng dụng vào *Applications*; lần đầu bấm chuột phải và chọn *Open* (nếu máy vẫn chặn: *System Settings → Privacy & Security → Open Anyway*). **Linux:** giải nén, chạy `pure-eye-studio`; `add-to-menu.sh` đưa phần mềm vào menu.

## Năm bước

1. **Ảnh.** Xem nhanh cả thư mục. Phần mềm gọi tên chim trong ảnh và cho biết *chắc chắn* hay *có lẽ*. Có chấm sao, nhãn màu, từ khóa, tìm kiếm. Xem được cả video, kể cả video RAW.
2. **Chọn.** Từng con chim được phóng to, kèm một từ: *nét*, *hơi mềm* hoặc *mờ*. Ảnh chụp liên tiếp nằm chung một thư mục, có sao nghĩa là *đã chọn*. Có cả công cụ cho ảnh người: mắt, khuôn mặt, dáng giống nhau.
3. **Chỉnh ảnh RAW.** Ánh sáng, màu sắc, đường cong, từng màu, ống kính, cắt, xoay thẳng, kiểu màu và 50 kiểu phim. Vùng chọn tự tìm chủ thể, nền hoặc bầu trời. Khử nhiễu bằng AI cho cả ảnh, chỉ phần nền hoặc chỉ chủ thể. Chân dung: da, nếp nhăn, 22 kiểu trang điểm, dáng mặt và người, cho một khuôn mặt hoặc tất cả. Xóa vật thể bằng AI, 17 kiểu ánh sáng và thời tiết, preset của Lightroom (.xmp, .lrtemplate) và bảng màu (.cube). Xuất ảnh lớn hơn đến 4 lần bằng AI.
4. **Chỉnh chi tiết.** Có sẵn một trình sửa ảnh đầy đủ, với menu, công cụ, lớp và mặt nạ quen thuộc như Photoshop. Phần này được làm từ mã nguồn mở của [PhotoCraft](https://github.com/storytold/photocraft). Ảnh mở ở 16 bit, các lớp được giữ trong tệp `.psd`, và kết quả hiện ở mọi bước. Việc nhỏ thì có *Sửa nhanh*.
5. **Bản đồ.** Mọi ảnh có địa điểm đều hiện trên bản đồ, không cần mạng cũng xem được.

![Chọn ảnh đẹp nhất](docs/img/vi-choose.webp)

![Cùng một chỗ ở ISO 10.000, trước và sau khi khử nhiễu bằng AI](docs/img/vi-noise.webp)

![Trình sửa ảnh đầy đủ trong bước 4](docs/img/vi-detail.webp)

## Có gì mới và sắp có gì

<!-- next -->
**Mới trong 1.8.0**

- Giống ảnh tôi đã chỉnh: ứng dụng tìm ra các thông số và giữ lại thành một kiểu màu
- Thay nền khác: 17 loại, tách người ra khỏi nền tốt hơn
- Xóa vật thừa bằng AI: trời xanh giữ đều màu, không còn vệt sáng
- Ảnh thẻ, phục hồi ảnh cũ, ghép thêm hình
- Cánh hoa rơi, lá thu, bong bóng, giấy màu, ánh sáng từ phía sau
- Quay lại từng bước, tới 200 bước, và Về ảnh gốc
- Tự cập nhật khi bạn cho phép
- Đưa ảnh lên đám mây, quét thẻ nhớ, eBird và Sách Đỏ cho tên chim
- An toàn hơn: đầy ổ đĩa, mất điện hay bản cập nhật hỏng không làm hư phần chỉnh ảnh

**Sắp tới**

- **đang làm**: Bản cho Mac dùng chip Intel
- **đang làm**: Linux trên máy ARM: phần khử nhiễu phải qua hết các bài thử
- **dự định**: Thư viện chim của riêng bạn: dạy ứng dụng bằng ảnh của bạn, tất cả trên máy của bạn
- **dự định**: Đăng nhập đám mây ngay trong ứng dụng (pCloud trước)
- **dự định**: Các kiểu phim cưới làm từ ảnh của bạn
- **dự định**: Cho phép AI khác điều khiển ứng dụng, khi bạn đồng ý (MCP)
- **dự định**: Chỉnh ảnh bằng lời: viết điều bạn muốn đổi. Miễn phí, cần card đồ họa mạnh
<!-- /next -->

Tất cả phiên bản: [CHANGELOG.md](CHANGELOG.md) · Kế hoạch: [ROADMAP.md](ROADMAP.md)

## Tất cả chức năng

![167 ảnh RAW, ứng dụng đánh dấu tấm đẹp nhất của mỗi loạt](docs/img/choose-people.webp)

<!-- functions -->
### 1. Ảnh: xem và sắp xếp

- Mở cả thư mục ngay: RAW của các máy thông dụng, JPEG, HEIC, TIFF, PNG, WebP và video
- Toàn màn hình với 50% (H), 100% (A) và Thông tin (I), so sánh nhiều ảnh, trình chiếu, nhiều cửa sổ
- Sao, màu, từ khóa, yêu thích, tìm theo chim, tên hoặc từ khóa
- Chép từ máy ảnh, quét cả thẻ nhớ trước, tháo thẻ an toàn
- Chép theo nhóm: mỗi loài chim, con vật hay người một thư mục; đánh dấu thư mục đã xong
- Đổi tên và chuyển đổi nhiều ảnh, trang in, gắn vị trí, đưa ảnh vào thư mục đám mây (pCloud, Google Drive, OneDrive, Dropbox, iCloud, MEGA, Box, Proton, Nextcloud)

### Tên chim

- Gọi tên ngay trên máy, không cần mạng: *chắc*, *có lẽ*, hoặc *Chưa chắc: A hay B?*
- Nhớ các tên bạn sửa; đặt tên một ảnh, các ảnh giống nhau theo cùng
- Chép tên, mở trong eBird, tình trạng trong Sách Đỏ (IUCN)

### 2. Chọn: ứng dụng chọn cùng bạn

- Cận cảnh từng con chim hoặc khuôn mặt, có chữ: *nét*, *hơi mềm*, *mờ*, và lý do khi thấy rõ
- Người: mở mắt, nhắm mắt, cười, mặt nét
- Nhóm: loạt ảnh, cùng cảnh, dáng giống nhau, cùng một người, kiểu ảnh
- Một nút chọn tấm đẹp nhất của mỗi loạt; có sao nghĩa là đã chọn
- Ví dụ: 167 ảnh RAW của một buổi chụp chân dung còn 30 tấm trong một lần bấm (loạt ảnh cách nhau 15 giây)

### 3. Chỉnh RAW

- **Tự động**, ánh sáng, màu sắc, đường cong, từng màu, tông màu, đen trắng, chi tiết, ống kính, hiệu chuẩn
- Cắt, xoay thẳng, tìm đường chân trời, phối cảnh, nhà cửa trong một bước
- Chỉnh giống nhau hoặc tự động cho nhiều ảnh, nhiều bản chỉnh cho một ảnh
- Lùi từng bước, tới 200 bước, cả sau khi đóng; *Về ảnh gốc*; so sánh trước và sau
- Tệp RAW không bao giờ bị thay đổi

### Kiểu màu

- Kiểu màu cho chim, người, phong cảnh, hằng ngày; nhóm được chọn theo nội dung ảnh
- **50 kiểu phim**: phim màu, phim dương bản, điện ảnh, ảnh lấy liền, đen trắng
- Preset Lightroom (.xmp, .lrtemplate), bảng màu (.cube), cả thư mục và gói .zip
- Lấy màu từ ảnh khác, cả ảnh chụp màn hình; **Giống ảnh tôi đã chỉnh** tìm ra thông số và giữ thành kiểu màu

### Vùng chọn tự tìm

- Người: da, khuôn mặt, mắt, dưới mắt, răng, môi, tóc, quần áo
- Toàn bộ: chủ thể, nền, bầu trời, vật trong khung, độ sáng, màu sắc
- Bằng tay: cọ, khung, vòng tròn, chuyển dần; cộng, trừ, giao nhau

### Chân dung

- Mụn và vết đỏ, nếp nhăn, quầng thâm, mịn da, vết trên cơ thể, nếp quần áo; vẫn giữ lỗ chân lông
- **22 kiểu trang điểm**, và chỉnh riêng môi, má, phấn mắt, kẻ mắt, mi, chân mày
- Dáng mặt và người, cọ đẩy; cho một người hoặc tất cả
- Lấy màu da từ ảnh khác

### AI trên máy của bạn

- **Khử nhiễu AI** cho cả ảnh, chỉ nền hoặc chỉ chủ thể
- **Xóa bằng AI**: tô lên vật thừa, nhấn Enter
- **Phóng to bằng AI**: 2 hoặc 4 lần
- Sửa ảnh hơi mờ, chi tiết thật, làm mờ nền

### Cảnh mới

- **17 kiểu ánh sáng và thời tiết**: nắng xuyên lá, qua cửa sổ, qua rèm, ngược nắng, tia nắng, gió bụi, nắng vàng, đèn mờ ảo, sương, cầu vồng, tuyết, mưa, cánh hoa, lá thu, bong bóng, giấy màu, sáng từ phía sau
- **17 loại nền**: màu, ảnh của bạn, phòng chụp, bầu trời, đèn thành phố, vườn, mùa thu, hoa, mặt bàn, sao đêm
- Ghép thêm hình, hợp ánh sáng, màu và bóng của ảnh
- **Ảnh thẻ**: chín cỡ, cân mắt, nền trắng hoặc xanh, trang in
- **Ảnh cũ**: xóa vết xước, tô màu ảnh đen trắng

### 4. Chỉnh chi tiết

- Trình sửa ảnh đầy đủ: menu, công cụ, lớp, mặt nạ, cọ, đóng dấu, xóa vết, chữ, 16 bit, tệp .psd
- *Sửa nhanh* cho việc nhỏ
- *Gửi sang Photoshop* thành tệp có hai lớp

### Xuất ảnh

- JPEG, TIFF 16 bit, PNG, WebP; chất lượng, dung lượng tối đa, cạnh dài, sRGB, Display P3, Adobe RGB
- Tên hoặc logo của bạn ở góc ảnh; *Thử lại* cho ảnh chưa xuất được

### 5. Bản đồ, phim và trợ lý

- Mọi ảnh có vị trí trên bản đồ, không cần mạng
- Làm phim có nhạc từ ảnh của bạn
- Trợ lý AI ở mọi bước: bấm gợi ý hoặc viết lời của bạn; *Câu lệnh của tôi* giữ các câu hay dùng
- Tin về chim bằng ngôn ngữ của bạn

### An toàn

- Không gửi gì đi khi bạn chưa đồng ý
- Đầy ổ đĩa, mất điện hay tệp hỏng không làm mất phần chỉnh ảnh
- Bản cập nhật có chữ ký: ứng dụng từ chối bản bị sửa hoặc không có chữ ký
<!-- /functions -->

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
