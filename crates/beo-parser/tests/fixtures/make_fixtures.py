"""Tạo hai PDF layout GIẢ (không có dữ liệu khách) mô phỏng hình học của một bản vẽ layout thật, để test bộ đọc.

Chạy: python3 make_fixtures.py   (cần reportlab). Kết quả: layout-right.pdf, layout-left.pdf
"""
from reportlab.pdfgen import canvas

H = 595.28


def build(path, stage_x, wall_x, gap_label, gap_from, gap_to):
    c = canvas.Canvas(path, pagesize=(841.89, H))
    c.setLineWidth(0.5)
    # hai tường dọc của sảnh
    c.line(124, H - 75, 124, H - 387)
    c.line(401, H - 75, 401, H - 387)
    # sân khấu 72 x 43 điểm (= 6 m x 3,6 m, 12 điểm/m) và lối đi 14 x 57 điểm (= 1,2 m x 4,8 m)
    c.rect(stage_x, H - 124, 72, 43)
    c.rect(stage_x + 29, H - 181, 14, 57)
    c.setFont("Helvetica", 8)
    c.drawString(stage_x + 20, H - 105, "6m x 3.6m")
    c.saveState()
    c.translate(stage_x + 40, H - 176)
    c.rotate(90)
    c.drawString(0, 0, "1.2m x 4.8m")
    c.restoreState()
    # đoạn thẳng đo khoảng cách từ cạnh sân khấu tới tường + nhãn nằm trên đoạn đó
    c.line(gap_from, H - 110, gap_to, H - 110)
    c.drawString((gap_from + gap_to) / 2 - 8, H - 107, gap_label)
    # nhãn gây nhiễu: không được nhận nhầm
    c.drawString(stage_x + 60, H - 160, "2m")
    c.line(stage_x + 66, H - 124, stage_x + 66, H - 150)
    c.drawString(60, H - 230, "26m")
    c.showPage()
    c.save()


# lệch phải: tường phải ở x = 401, cạnh phải sân khấu ở x = 309 -> 91,2 điểm = 7,6 m
build("layout-right.pdf", 237, 401, "7.6m", 309, 309 + 7.6 * 12)
# lệch trái (bản vẽ giả đối xứng): tường trái ở x = 124, cạnh trái sân khấu ở x = 184 -> 60 điểm = 5 m
build("layout-left.pdf", 184, 124, "5m", 124, 184)
