// Tải / xuất file KHÔNG rời khỏi app. Mọi link `<a download>` (kể cả nút app tự tạo) đi qua đây: tải nội dung ngầm rồi mới
// lưu. App mở từ biểu tượng ngoài màn hình chính của iPhone không có nút quay lại: để link tự mở file là kẹt ở màn hình
// xem trước, phải tắt app (L039). Trên iPhone/iPad: hiện hộp có "Lưu / Chia sẻ" và "✕ Đóng"; máy khác: lưu thẳng về máy.
(function () {
  'use strict';
  if (window.__taiFile) return;
  var ios = /iP(hone|ad|od)/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
  var tuBieuTuong = navigator.standalone === true;
  var hop = null, huy = null;

  function tao(the, lop, chu) {
    var e = document.createElement(the);
    if (lop) e.className = lop;
    if (chu) e.textContent = chu;
    return e;
  }
  function nutBam(chu, lop, viec) {
    var n = tao('button', lop, chu);
    n.type = 'button';
    n.onclick = viec;
    return n;
  }
  function dong() {
    if (huy) { huy.abort(); huy = null; }
    if (hop) { hop.remove(); hop = null; }
  }
  // Hộp nhỏ giữa màn hình; luôn có nút ✕ Đóng
  function hien(tieuDe, noiDung, nut) {
    if (hop) hop.remove();
    hop = tao('div', 'tf-nen');
    var o = tao('div', 'tf-hop');
    o.setAttribute('role', 'dialog');
    o.setAttribute('aria-modal', 'true');
    o.setAttribute('aria-label', tieuDe);
    o.appendChild(tao('b', 'tf-tieu-de', tieuDe));
    if (noiDung) o.appendChild(tao('p', 'tf-chu', noiDung));
    var hang = tao('div', 'tf-nut');
    if (nut) hang.appendChild(nut);
    var x = nutBam('✕ Đóng', 'tf-dong', dong);
    hang.appendChild(x);
    o.appendChild(hang);
    hop.appendChild(o);
    hop.onclick = function (e) { if (e.target === hop) dong(); };
    document.body.appendChild(hop);
    (nut || x).focus();
  }
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && hop) dong(); });

  function tenFile(cd, goi, url) {
    var m = /filename\*=UTF-8''([^;]+)/i.exec(cd || '');
    if (m) { try { return decodeURIComponent(m[1]); } catch (e) { /* dùng tên thường */ } }
    m = /filename="([^"]+)"/i.exec(cd || '');
    return (m && m[1]) || goi || decodeURIComponent(url.split(/[?#]/)[0].split('/').pop()) || 'tai-ve';
  }
  function luuThang(blob, ten) {
    var url = URL.createObjectURL(blob), a = document.createElement('a');
    a.href = url;
    a.download = ten;
    a.setAttribute('data-tf', '1');
    a.style.display = 'none';
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(function () { URL.revokeObjectURL(url); }, 60000);
  }
  function co(n) { return n < 1048576 ? Math.max(1, Math.round(n / 1024)) + ' KB' : (n / 1048576).toFixed(1).replace('.', ',') + ' MB'; }
  function xong(blob, ten) {
    if (!ios) { dong(); luuThang(blob, ten); return; }
    var file = new File([blob], ten, { type: blob.type || 'application/octet-stream' });
    var chiaSe = false;
    try { chiaSe = !!(navigator.canShare && navigator.canShare({ files: [file] })); } catch (e) { /* máy cũ */ }
    var nut = null, chu = ten + ' · ' + co(blob.size);
    if (chiaSe) {
      nut = nutBam('Lưu / Chia sẻ', 'tf-chinh', function () {
        navigator.share({ files: [file] }).then(dong, function (e) {
          if (e && e.name === 'AbortError') return; // người dùng đóng bảng chia sẻ: giữ hộp để bấm lại
          hien('Không lưu được file', 'Máy không mở được bảng chia sẻ. Hãy thử lại.');
        });
      });
      chu += '. Bấm Lưu / Chia sẻ rồi chọn "Lưu vào Tệp" hoặc nơi muốn gửi.';
    } else if (!tuBieuTuong) {
      nut = nutBam('Lưu file', 'tf-chinh', function () { dong(); luuThang(blob, ten); });
    } else {
      chu += '. Máy này chưa cho lưu file từ biểu tượng ngoài màn hình chính. Hãy mở app bằng Safari để tải.';
    }
    hien('File đã sẵn sàng', chu, nut);
  }
  // Câu lỗi của máy chủ (chữ thường hoặc JSON {message})
  function cauLoi(r, chu) {
    var m = '';
    try { var j = JSON.parse(chu); m = j.message || j.error || ''; } catch (e) {
      if (chu.length < 400 && chu.indexOf('<') < 0) m = chu.trim();
    }
    if (m) return m;
    if (r.status === 401 || r.status === 403) return 'Bạn không có quyền tải file này hoặc phiên đăng nhập đã hết hạn.';
    if (r.status === 404) return 'Không tìm thấy file.';
    if (r.status === 413) return 'Dữ liệu quá lớn để xuất. Hãy lọc bớt rồi xuất lại.';
    return 'Máy chủ báo lỗi ' + r.status + '. Hãy thử lại.';
  }
  function tai(url, goi) {
    dong();
    var ngat = huy = new AbortController();
    hien('Đang tải file…', 'Bấm Đóng nếu muốn dừng.');
    fetch(url, { signal: ngat.signal, credentials: 'same-origin' }).then(function (r) {
      if (!r.ok) return r.text().then(function (t) { throw { cau: cauLoi(r, t) }; });
      var cd = r.headers.get('content-disposition');
      if (r.redirected && !cd) throw { cau: 'Phiên đăng nhập đã hết hạn. Hãy đăng nhập lại.' };
      return r.blob().then(function (b) {
        if (huy !== ngat) return;
        huy = null;
        xong(b, tenFile(cd, goi, url));
      });
    }).catch(function (e) {
      if (huy !== ngat) return; // đã bấm Đóng hoặc tải file khác
      huy = null;
      hien('Không tải được file', (e && e.cau) || 'Mất kết nối. Kiểm tra mạng rồi thử lại.');
    });
  }
  function tuBase64(href, goi) {
    var p = href.indexOf(','), kieu = href.slice(5, p).split(';')[0], s = atob(href.slice(p + 1));
    var b = new Uint8Array(s.length);
    for (var i = 0; i < s.length; i++) b[i] = s.charCodeAt(i);
    xong(new Blob([b], { type: kieu }), goi || 'tai-ve');
  }
  document.addEventListener('click', function (e) {
    var a = e.target && e.target.closest && e.target.closest('a[download]');
    if (!a || a.hasAttribute('data-tf') || e.defaultPrevented || e.button || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
    var href = a.href || '';
    if (/^data:[^,]*;base64,/.test(href)) {
      e.preventDefault();
      tuBase64(href, a.getAttribute('download'));
      return;
    }
    if (a.origin !== location.origin) return;
    e.preventDefault();
    e.stopPropagation();
    tai(href, a.getAttribute('download'));
  }, true);

  // "Xuất PDF" (in trang) trên điện thoại: mở lớp phủ trong app có nút In và ✕ Đóng, thay cho cửa sổ mới không có nút thoát.
  // Trả false trên máy tính để dùng cửa sổ in như cũ.
  function inTrang(html) {
    if (!(ios || window.matchMedia('(pointer: coarse)').matches)) return false;
    var vo = tao('div', 'tf-in');
    var thanh = tao('div', 'tf-in-thanh');
    function thoat() { document.documentElement.classList.remove('tf-dang-in'); vo.remove(); }
    thanh.appendChild(nutBam('✕ Đóng', 'tf-dong', thoat));
    thanh.appendChild(nutBam('In / Lưu PDF', 'tf-chinh', function () { window.print(); }));
    vo.appendChild(thanh);
    var trang = tao('div', 'tf-in-trang');
    var doc = new DOMParser().parseFromString(html, 'text/html');
    var goc = trang.attachShadow({ mode: 'open' }); // kiểu chữ của trang in không lẫn vào app
    doc.querySelectorAll('style').forEach(function (s) {
      var k = document.createElement('style');
      k.textContent = s.textContent.replace(/(^|})\s*body\s*{/g, '$1 .than{');
      goc.appendChild(k);
    });
    var than = tao('div', 'than');
    while (doc.body.firstChild) than.appendChild(doc.body.firstChild);
    goc.appendChild(than);
    vo.appendChild(trang);
    document.body.appendChild(vo);
    document.documentElement.classList.add('tf-dang-in');
    return true;
  }
  window.__taiFile = { tai: tai, inTrang: inTrang };
})();
