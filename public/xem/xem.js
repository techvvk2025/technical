/* Trình xem file trong app: PDF (pdf.js), ảnh, Word .docx (docx-preview), bảng tính (JSON từ server).
 * Không dùng CDN: mọi thư viện nằm trong /xem/.
 * Cách dùng: phần tử <div class="tx-khung" data-tx-loai="pdf|anh|word|bang" data-tx-url="..."> trong trang.
 * File này tự phát hiện khung mới (MutationObserver), tự dọn khi khung bị gỡ khỏi trang.
 * Nút phóng to/thu nhỏ: <button data-tx-zoom="+|-|1"> nằm trong cùng phần tử cha có class "tx-vo". */
(function () {
  'use strict';
  if (window.TxXem) return;
  var B = '/xem/';
  var ZMIN = 0.5, ZMAX = 5, BUOC = 1.25;
  var PDF_MAX_PX = 12e6; // giới hạn điểm ảnh một trang (iPhone giới hạn canvas khoảng 16,7 triệu)
  var PDF_RONG_TOI_DA = 1000; // "Vừa khung" của PDF trên màn hình rộng: tối đa 1000px cho dễ đọc
  var dangMo = [];

  // ------------------------------------------------------------ nạp thư viện khi cần
  var pdfLib = null, docxLib = null;
  function napScript(src) {
    return new Promise(function (ok, loi) {
      var s = document.createElement('script');
      s.src = src;
      s.onload = ok;
      s.onerror = function () { loi(new Error('Không tải được thư viện xem file. Tải lại trang rồi thử lại.')); };
      document.head.appendChild(s);
    });
  }
  function pdfjs() {
    if (!pdfLib) {
      pdfLib = import(B + 'pdfjs/pdf.min.mjs').then(function (m) {
        m.GlobalWorkerOptions.workerSrc = B + 'pdfjs/pdf.worker.min.mjs';
        return m;
      });
      pdfLib.catch(function () { pdfLib = null; });
    }
    return pdfLib;
  }
  function docx() {
    if (!docxLib) {
      docxLib = (window.JSZip ? Promise.resolve() : napScript(B + 'jszip.min.js'))
        .then(function () { return window.docx ? null : napScript(B + 'docx-preview.min.js'); })
        .then(function () { return window.docx; });
      docxLib.catch(function () { docxLib = null; });
    }
    return docxLib;
  }

  function layFile(url, json) {
    return fetch(url, { credentials: 'same-origin' }).then(function (r) {
      if (!r.ok) {
        return r.text().catch(function () { return ''; }).then(function (t) {
          t = (t || '').trim();
          if (r.status === 401) t = 'Phiên đăng nhập đã hết. Tải lại trang để đăng nhập lại.';
          if (!t || t.length > 300 || t.charAt(0) === '<') t = 'Máy chủ trả lỗi ' + r.status + '. Thử lại sau ít phút.';
          throw new Error(t);
        });
      }
      return json ? r.json() : r.arrayBuffer();
    });
  }

  function tao(tag, cls, chu) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (chu != null) e.textContent = chu;
    return e;
  }

  // ------------------------------------------------------------ một khung xem
  function Khung(el) {
    this.el = el;
    this.loai = el.getAttribute('data-tx-loai');
    this.url = el.getAttribute('data-tx-url');
    this.z = 1;
    this.fit = 1;
    this.huy = false;
    // Mọi phần con do file này dựng NẰM TRONG khung (Leptos dựng khung rỗng), để không lệch phần Leptos quản lý:
    // .tx-tb (báo đang mở / lỗi) · .tx-cuon (vùng cuộn, chứa .tx-noi) · .tx-tab (dãy sheet của bảng tính, ở dưới)
    this.cuon = tao('div', 'tx-cuon');
    this.noi = tao('div', 'tx-noi');
    this.tb = tao('p', 'tx-tb', 'ĐANG MỞ FILE…');
    el.textContent = '';
    el.appendChild(this.tb);
    this.cuon.appendChild(this.noi);
    el.appendChild(this.cuon);
    var k = this;
    this.ro = window.ResizeObserver ? new ResizeObserver(function () { k.doFit(); }) : null;
    if (this.ro) this.ro.observe(this.cuon);
    ganPinch(this);
    var mo = { pdf: this.moPdf, anh: this.moAnh, word: this.moWord, bang: this.moBang }[this.loai];
    if (!mo) return this.loi('Định dạng này không xem trong app được. Hãy tải file về máy.');
    Promise.resolve().then(function () { return mo.call(k); })
      .then(function () { if (!k.huy) { k.tb.remove(); k.doFit(); } })
      .catch(function (e) { k.loi((e && e.message) || 'Không mở được file.'); });
  }
  // Dải báo lỗi: "Không mở được file <tên>" · "Lý do: …" · nút Thử lại · Tải file ⬇ (khi có đường dẫn tải)
  Khung.prototype.loi = function (m) {
    if (this.huy) return;
    var el = this.el, tb = this.tb;
    tb.textContent = '';
    tb.className = 'tx-tb loi';
    tb.setAttribute('role', 'alert');
    var ten = el.getAttribute('aria-label') || '';
    tb.appendChild(tao('b', null, 'Không mở được file' + (ten ? ' ' + ten : '')));
    tb.appendChild(tao('span', null, 'Lý do: ' + m));
    var nut = tao('span', 'tx-nut');
    var lai = tao('button', null, 'Thử lại');
    lai.type = 'button';
    lai.onclick = function () { taoLai(el); };
    nut.appendChild(lai);
    var tai = el.getAttribute('data-tx-tai');
    if (tai) {
      var a = tao('a', null, 'Tải file ⬇');
      a.href = tai;
      a.setAttribute('download', '');
      a.setAttribute('rel', 'external');
      nut.appendChild(a);
    }
    tb.appendChild(nut);
    if (!tb.isConnected) el.insertBefore(tb, this.cuon);
    this.noi.textContent = '';
    if (this.tab) { this.tab.remove(); this.tab = null; }
  };
  Khung.prototype.rongKhung = function () { return Math.max(100, this.cuon.clientWidth - 16); };
  Khung.prototype.caoKhung = function () { return Math.max(100, this.cuon.clientHeight - 16); };
  Khung.prototype.hienPhanTram = function () {
    var vo = this.el.parentNode;
    var o = vo && vo.querySelector('.tx-pt');
    if (o) o.textContent = Math.round(this.fit * this.z * (this.loai === 'pdf' ? 3 / 4 : 1) * 100) + '%';
  };
  Khung.prototype.datZ = function (z, tamX, tamY) {
    z = Math.min(ZMAX, Math.max(ZMIN, z));
    var cu = this.z;
    if (Math.abs(z - cu) < 1e-3) return;
    var el = this.cuon;
    // giữ điểm đang nhìn (giữa khung hoặc giữa hai ngón tay) đứng yên khi phóng
    if (tamX == null) { tamX = el.clientWidth / 2; tamY = el.clientHeight / 2; }
    var x = el.scrollLeft + tamX, y = el.scrollTop + tamY;
    this.z = z;
    this.apDung(true);
    el.scrollLeft = x * (z / cu) - tamX;
    el.scrollTop = y * (z / cu) - tamY;
  };
  Khung.prototype.doFit = function () {
    if (this.huy) return;
    var f = this.tinhFit ? this.tinhFit() : 1;
    if (f > 0 && isFinite(f)) this.fit = f;
    this.apDung(false);
  };
  Khung.prototype.apDung = function (dangPhong) {
    this.hienPhanTram();
    if (this.apDungRieng) return this.apDungRieng(dangPhong);
    this.noi.style.zoom = String(this.fit * this.z);
  };
  Khung.prototype.dong = function () {
    this.huy = true;
    if (this.ro) this.ro.disconnect();
    if (this.io) this.io.disconnect();
    clearTimeout(this.henVe);
    if (this.doc) { try { this.doc.loadingTask.destroy(); } catch (e) {} }
  };

  // ------------------------------------------------------------ PDF
  Khung.prototype.moPdf = function () {
    var k = this;
    return Promise.all([pdfjs(), layFile(this.url)]).then(function (a) {
      var lib = a[0];
      return lib.getDocument({
        data: new Uint8Array(a[1]),
        isEvalSupported: false,
        cMapUrl: B + 'pdfjs/cmaps/',
        cMapPacked: true,
        standardFontDataUrl: B + 'pdfjs/standard_fonts/',
        wasmUrl: B + 'pdfjs/wasm/',
        enableXfa: false
      }).promise;
    }).then(function (doc) {
      if (k.huy) { doc.loadingTask.destroy(); return; }
      k.doc = doc;
      var cacTrang = [];
      for (var i = 1; i <= doc.numPages; i++) cacTrang.push(doc.getPage(i));
      return Promise.all(cacTrang);
    }).then(function (pages) {
      if (!pages || k.huy) return;
      k.trang = pages.map(function (p) {
        var vp = p.getViewport({ scale: 1 });
        var o = tao('div', 'tx-trang');
        o.style.aspectRatio = vp.width + ' / ' + vp.height;
        k.noi.appendChild(o);
        return { p: p, w: vp.width, h: vp.height, o: o, c: null, tiLe: 0, dangVe: null, thay: false };
      });
      k.noi.classList.add('pdf');
      k.io = window.IntersectionObserver ? new IntersectionObserver(function (es) {
        es.forEach(function (e) {
          var t = k.trang[[].indexOf.call(k.noi.children, e.target)];
          if (t) { t.thay = e.isIntersecting; if (t.thay) k.ve(t); }
        });
      }, { root: k.cuon, rootMargin: '600px 0px' }) : null;
      k.trang.forEach(function (t) { if (k.io) k.io.observe(t.o); else { t.thay = true; } });
    });
  };
  Khung.prototype.tinhFitPdf = function () {
    var w = this.trang && this.trang.length ? Math.max.apply(null, this.trang.map(function (t) { return t.w; })) : 600;
    return Math.min(this.rongKhung(), PDF_RONG_TOI_DA) / w;
  };
  Khung.prototype.ve = function (t) {
    var k = this;
    var cssW = t.w * k.fit * k.z;
    var dpr = window.devicePixelRatio || 1;
    var s = (cssW * dpr) / t.w;
    var tran = Math.sqrt(PDF_MAX_PX / (t.w * t.h));
    if (s > tran) s = tran;
    if (Math.abs(s - t.tiLe) / s < 0.05 || t.dangVe) return;
    var vp = t.p.getViewport({ scale: s });
    var c = document.createElement('canvas');
    c.width = Math.floor(vp.width);
    c.height = Math.floor(vp.height);
    var task = t.p.render({ canvasContext: c.getContext('2d'), viewport: vp });
    t.dangVe = task;
    task.promise.then(function () {
      t.dangVe = null;
      if (k.huy) return;
      if (t.c) t.c.remove();
      t.c = c;
      t.tiLe = s;
      t.o.appendChild(c);
      // phóng tiếp trong lúc đang vẽ: vẽ lại theo cỡ mới
      if (t.thay) k.ve(t);
    }).catch(function () { t.dangVe = null; });
  };
  Khung.prototype.apDungPdf = function (dangPhong) {
    var k = this;
    if (!k.trang) return;
    var rong = Math.max.apply(null, k.trang.map(function (t) { return t.w; }));
    k.noi.style.width = (rong * k.fit * k.z) + 'px';
    clearTimeout(k.henVe);
    k.henVe = setTimeout(function () {
      k.trang.forEach(function (t) { if (t.thay) k.ve(t); });
    }, dangPhong ? 250 : 0);
  };

  // ------------------------------------------------------------ Ảnh
  Khung.prototype.moAnh = function () {
    var k = this;
    return layFile(this.url).then(function (buf) {
      return new Promise(function (ok, loi) {
        var img = new Image();
        k.urlAnh = URL.createObjectURL(new Blob([buf]));
        img.onload = function () { ok(img); };
        img.onerror = function () { loi(new Error('Không hiện được ảnh này.')); };
        img.src = k.urlAnh;
      });
    }).then(function (img) {
      if (k.huy) return;
      img.className = 'tx-anh';
      img.alt = '';
      k.anh = img;
      k.noi.appendChild(img);
    });
  };
  Khung.prototype.tinhFitAnh = function () {
    if (!this.anh) return 1;
    return Math.min(this.rongKhung() / this.anh.naturalWidth, this.caoKhung() / this.anh.naturalHeight, 1);
  };
  Khung.prototype.apDungAnh = function () {
    if (!this.anh) return;
    this.anh.style.width = (this.anh.naturalWidth * this.fit * this.z) + 'px';
  };

  // ------------------------------------------------------------ Word .docx
  Khung.prototype.moWord = function () {
    var k = this;
    return Promise.all([docx(), layFile(this.url)]).then(function (a) {
      if (k.huy) return;
      var lib = a[0];
      if (!lib || !lib.renderAsync) throw new Error('Không tải được thư viện xem Word.');
      k.noi.classList.add('word');
      return lib.renderAsync(a[1], k.noi, k.noi, {
        inWrapper: true, ignoreWidth: false, ignoreHeight: false, breakPages: true,
        renderHeaders: true, renderFooters: true, renderFootnotes: true, renderEndnotes: true,
        useBase64URL: true, experimental: false, ignoreLastRenderedPageBreak: true
      });
    }).catch(function (e) {
      if (e && /zip|end of central|corrupt/i.test(String(e.message))) throw new Error('Không đọc được file Word này (file hỏng hoặc không phải .docx).');
      throw e;
    });
  };
  Khung.prototype.tinhFitNoi = function () {
    var z = this.noi.style.zoom;
    this.noi.style.zoom = '1';
    var w = this.noi.scrollWidth;
    this.noi.style.zoom = z;
    return w > 0 ? Math.min(this.rongKhung() / w, this.loai === 'bang' ? 1 : 1.5) : 1;
  };

  // ------------------------------------------------------------ Bảng tính
  Khung.prototype.moBang = function () {
    var k = this;
    return layFile(this.url, true).then(function (d) {
      if (k.huy) return;
      var ds = (d && d.trang) || [];
      if (!ds.length) throw new Error('File bảng tính không có trang tính nào.');
      k.noi.classList.add('bang');
      var tab = tao('div', 'tx-tab');
      var dsNut = tao('span', 'tx-ds');
      var vung = tao('div', 'tx-vung');
      ds.forEach(function (tr, i) {
        var b = tao('button', i === 0 ? 'on' : '', tr.ten || ('Trang ' + (i + 1)));
        b.type = 'button';
        b.onclick = function () {
          [].forEach.call(dsNut.children, function (x) { x.className = ''; });
          b.className = 'on';
          veBang(vung, tr);
          k.cuon.scrollTop = 0; k.cuon.scrollLeft = 0;
          k.doFit();
        };
        dsNut.appendChild(b);
      });
      tab.appendChild(dsNut);
      tab.appendChild(tao('span', 'tx-ghi', ds.length + ' sheet' + (d.cat_bot_trang ? ' (chỉ hiện ' + ds.length + ' sheet đầu)' : '')));
      // dãy chọn sheet ở DƯỚI khung xem, ngoài vùng cuộn
      k.el.appendChild(tab);
      k.tab = tab;
      k.noi.appendChild(vung);
      veBang(vung, ds[0]);
    });
  };
  function tenCot(i) {
    var s = '';
    i++;
    while (i > 0) { var m = (i - 1) % 26; s = String.fromCharCode(65 + m) + s; i = Math.floor((i - 1) / 26); }
    return s;
  }
  function veBang(vung, tr) {
    vung.textContent = '';
    var dong = tr.dong || [];
    if (!dong.length) { vung.appendChild(tao('p', 'tx-tb', 'Trang tính này trống.')); return; }
    var soCot = 0;
    dong.forEach(function (r) { if (r.length > soCot) soCot = r.length; });
    var t = tao('table', 'tx-bang');
    var th = tao('tr');
    th.appendChild(tao('th', 'goc', ''));
    for (var c = 0; c < soCot; c++) th.appendChild(tao('th', null, tenCot(c)));
    var thead = tao('thead'); thead.appendChild(th); t.appendChild(thead);
    var tb = tao('tbody');
    dong.forEach(function (r, i) {
      var tr2 = tao('tr');
      tr2.appendChild(tao('th', null, String(i + 1)));
      for (var c = 0; c < soCot; c++) {
        var v = r[c] || '';
        var td = tao('td', /^-?[\d.,]+%?$/.test(v) ? 'so' : null, v);
        tr2.appendChild(td);
      }
      tb.appendChild(tr2);
    });
    t.appendChild(tb);
    vung.appendChild(t);
    if (tr.cat_bot) vung.appendChild(tao('p', 'tx-ghi', 'Bảng quá lớn: chỉ hiện phần đầu. Tải file về máy để xem đủ.'));
  }

  // ------------------------------------------------------------ chụm hai ngón tay để phóng
  function ganPinch(k) {
    var el = k.cuon, dau = null;
    function kc(t) { var x = t[0].clientX - t[1].clientX, y = t[0].clientY - t[1].clientY; return Math.sqrt(x * x + y * y); }
    el.addEventListener('touchstart', function (e) {
      if (e.touches.length === 2) {
        var r = el.getBoundingClientRect();
        dau = { d: kc(e.touches), z: k.z,
          x: (e.touches[0].clientX + e.touches[1].clientX) / 2 - r.left,
          y: (e.touches[0].clientY + e.touches[1].clientY) / 2 - r.top };
      }
    }, { passive: true });
    el.addEventListener('touchmove', function (e) {
      if (!dau || e.touches.length !== 2) return;
      e.preventDefault();
      k.datZ(dau.z * kc(e.touches) / dau.d, dau.x, dau.y);
    }, { passive: false });
    el.addEventListener('touchend', function (e) { if (e.touches.length < 2) dau = null; });
    el.addEventListener('touchcancel', function () { dau = null; });
    // Ctrl + lăn chuột trên máy tính (và chụm trên touchpad)
    el.addEventListener('wheel', function (e) {
      if (!e.ctrlKey) return;
      e.preventDefault();
      var r = el.getBoundingClientRect();
      k.datZ(k.z * Math.exp(-e.deltaY / 300), e.clientX - r.left, e.clientY - r.top);
    }, { passive: false });
  }

  // ------------------------------------------------------------ quản lý khung trên trang
  function taoLai(el) {
    var k = el._tx;
    if (k) {
      k.dong();
      if (k.tab && k.tab.parentNode) k.tab.remove();
      dangMo = dangMo.filter(function (x) { return x !== k; });
    }
    el._tx = null;
    khoiTao(el);
  }
  function khoiTao(el) {
    if (el._tx) return;
    var k = new Khung(el);
    var rieng = {
      pdf: [k.tinhFitPdf, k.apDungPdf],
      anh: [k.tinhFitAnh, k.apDungAnh],
      word: [k.tinhFitNoi, null],
      bang: [k.tinhFitNoi, null]
    }[k.loai];
    if (rieng) { k.tinhFit = rieng[0]; k.apDungRieng = rieng[1]; }
    el._tx = k;
    dangMo.push(k);
  }
  function quet() {
    dangMo = dangMo.filter(function (k) {
      if (k.el.isConnected) return true;
      k.dong();
      if (k.urlAnh) URL.revokeObjectURL(k.urlAnh);
      if (k.tab && k.tab.parentNode) k.tab.remove();
      return false;
    });
    [].forEach.call(document.querySelectorAll('.tx-khung[data-tx-url]'), function (el) {
      var k = el._tx;
      // Leptos có thể giữ nguyên phần tử và chỉ đổi thuộc tính khi chọn file khác: mở lại theo file mới
      if (k && (k.url !== el.getAttribute('data-tx-url') || k.loai !== el.getAttribute('data-tx-loai'))) taoLai(el);
      else khoiTao(el);
    });
    // khung toàn màn hình đang mở: khóa cuộn trang phía sau
    document.documentElement.classList.toggle('tx-mo', !!document.querySelector('.tx-man'));
  }
  document.addEventListener('click', function (e) {
    var b = e.target.closest && e.target.closest('[data-tx-zoom]');
    if (!b) return;
    var vo = b.closest('.tx-vo');
    var el = vo && vo.querySelector('.tx-khung');
    var k = el && el._tx;
    if (!k) return;
    var v = b.getAttribute('data-tx-zoom');
    if (v === '+') k.datZ(k.z * BUOC);
    else if (v === '-') k.datZ(k.z / BUOC);
    else { k.z = 1; k.doFit(); k.cuon.scrollTop = 0; k.cuon.scrollLeft = 0; }
  });
  function batDau() {
    quet();
    var hen = false;
    new MutationObserver(function () {
      if (hen) return;
      hen = true;
      requestAnimationFrame(function () { hen = false; quet(); });
    }).observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['data-tx-url', 'data-tx-loai'] });
  }
  if (document.body) batDau(); else document.addEventListener('DOMContentLoaded', batDau);
  window.TxXem = { quet: quet };
})();
