// Mất kết nối tới máy chủ: hiện thanh báo tiếng Việt có nút "Thử lại", và tự tải lại trang khi máy chủ trả lời được.
// Bọc `fetch` cho các hàm máy chủ (/api/...). KHÔNG tự gửi lại yêu cầu: yêu cầu ghi có thể đã tới máy chủ, gửi lại sẽ ghi 2 lần.
(function () {
  'use strict';
  var goc = window.fetch;
  if (!goc || window.__ketNoi) return;
  window.__ketNoi = true;
  var HOI_LAI = 3000, KHOA = 'ket-noi-tu-tai', TOI_DA = 2, TRONG = 60000;
  var thanh = null, chu = null, hen = null, dangRoi = false, daNhap = false, trang = location.href, denKhi = 0;

  // Người dùng đã gõ / chọn gì ở trang này chưa: có thì không tự tải lại, kẻo mất nội dung đang nhập
  document.addEventListener('input', function () {
    if (trang !== location.href) trang = location.href;
    daNhap = trang;
  }, true);
  function dangNhapDo() {
    return dangGui() || daNhap === location.href || !!document.querySelector('[role="dialog"]');
  }
  // Ảnh của form vừa lưu còn đang gửi (components/anh/hang_gui.rs): không tự tải lại, và hỏi trước khi đóng trang
  function dangGui() { return document.documentElement.hasAttribute('data-dang-gui'); }
  function roi(e) {
    dangRoi = true;
    if (e && e.type === 'beforeunload' && dangGui()) {
      e.preventDefault();
      setTimeout(function () { dangRoi = false; }, 1000);
    }
  }
  window.addEventListener('beforeunload', roi);
  window.addEventListener('pagehide', roi);
  window.addEventListener('pageshow', function () { dangRoi = false; });

  function taiLai() { location.reload(); }
  function duocTuTai() {
    var ds;
    try { ds = JSON.parse(sessionStorage.getItem(KHOA) || '[]'); } catch (e) { return false; }
    var gio = Date.now();
    ds = ds.filter(function (t) { return gio - t < TRONG; });
    if (ds.length >= TOI_DA) return false;
    ds.push(gio);
    try { sessionStorage.setItem(KHOA, JSON.stringify(ds)); } catch (e) { return false; }
    return true;
  }
  function hien(noiDung) {
    if (!thanh) {
      thanh = document.createElement('div');
      thanh.className = 'kn-thanh';
      thanh.setAttribute('role', 'alert');
      chu = document.createElement('span');
      var nut = document.createElement('button');
      nut.type = 'button';
      nut.textContent = 'Thử lại';
      nut.onclick = taiLai;
      thanh.appendChild(chu);
      thanh.appendChild(nut);
    }
    if (chu.textContent !== noiDung) chu.textContent = noiDung;
    if (!thanh.isConnected) document.body.appendChild(thanh);
  }
  function hoi() {
    hen = null;
    goc.call(window, '/healthz?kn=' + Date.now(), { cache: 'no-store' }).then(function (r) {
      if (!r.ok) throw new Error('chưa sẵn sàng');
      if (!dangNhapDo() && duocTuTai()) return taiLai();
      hien('Đã có kết nối lại. Bấm Thử lại để tải lại trang (nội dung đang nhập dở sẽ mất).');
    }).catch(henHoi);
  }
  function henHoi() {
    if (!hen && !dangRoi) hen = setTimeout(hoi, HOI_LAI);
  }
  function matKetNoi() {
    // Trang đang được đóng / chuyển thì trình duyệt cũng hủy yêu cầu: chờ một nhịp rồi mới báo
    if (denKhi) return;
    denKhi = setTimeout(function () {
      denKhi = 0;
      if (dangRoi) return;
      hien('Mất kết nối với máy chủ. Kiểm tra mạng rồi bấm Thử lại. App đang tự kết nối lại…');
      henHoi();
    }, 400);
  }
  function laHamMayChu(vao) {
    try {
      var u = new URL(typeof vao === 'string' ? vao : vao.url || String(vao), location.href);
      return u.origin === location.origin && u.pathname.indexOf('/api/') === 0;
    } catch (e) { return false; }
  }
  window.fetch = function (vao, tuyChon) {
    var kq = goc.call(window, vao, tuyChon);
    if (!laHamMayChu(vao)) return kq;
    return kq.then(function (r) {
      // 502 / 503 / 504: máy chủ đang khởi động lại
      if (r.status >= 502 && r.status <= 504) matKetNoi();
      return r;
    }, function (e) {
      if (!e || e.name !== 'AbortError') matKetNoi();
      throw e;
    });
  };
})();
