// 🐟 テーマ切替とコピー、泡・スクロール出現などの小さな動き
(function () {
  var root = document.documentElement;
  var toggle = document.getElementById('theme-toggle');
  var reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  function label() {
    toggle.textContent = root.dataset.theme === 'light' ? '🐟 深海' : '🌊 浅瀬';
  }
  label();
  toggle.addEventListener('click', function () {
    // 🌗 旧テーマの背景色の幕を重ねて薄れさせ、色をクロスフェードさせる
    var veil = null;
    if (!reduced) {
      veil = document.createElement('div');
      veil.className = 'theme-veil';
      veil.style.background = getComputedStyle(root).getPropertyValue('--bg');
      document.body.appendChild(veil);
      root.classList.add('theme-anim');
    }
    root.dataset.theme = root.dataset.theme === 'light' ? 'dark' : 'light';
    try { localStorage.setItem('sabalang-theme', root.dataset.theme); } catch (e) {}
    label();
    if (veil) {
      requestAnimationFrame(function () { veil.classList.add('fade'); });
      setTimeout(function () {
        veil.remove();
        root.classList.remove('theme-anim');
      }, 600);
    }
  });
  document.querySelectorAll('.copy').forEach(function (button) {
    button.addEventListener('click', function () {
      var target = document.getElementById(button.dataset.copy);
      if (!target) return;
      var done = function () {
        var before = button.textContent;
        button.textContent = 'コピー済み';
        button.classList.remove('copied');
        void button.offsetWidth;
        button.classList.add('copied');
        setTimeout(function () {
          button.textContent = before;
          button.classList.remove('copied');
        }, 1600);
      };
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(target.innerText).then(done, done);
      } else { done(); }
    });
  });
  // 🫧 泡を生成する。大小・速度・ゆらぎを散らし、スマートフォンでは数を絞る
  if (!reduced) {
    var sea = document.querySelector('.bubbles');
    if (sea) {
      var count = window.innerWidth <= 760 ? 9 : 16;
      for (var i = 0; i < count; i++) {
        var bubble = document.createElement('span');
        bubble.className = 'bubble';
        var size = 4 + Math.random() * 13;
        bubble.style.setProperty('--x', (Math.random() * 97) + '%');
        bubble.style.setProperty('--s', size.toFixed(1) + 'px');
        bubble.style.setProperty('--d', (11 + Math.random() * 13).toFixed(1) + 's');
        bubble.style.setProperty('--delay', (-Math.random() * 22).toFixed(1) + 's');
        bubble.style.setProperty('--sway', ((Math.random() * 26) - 13).toFixed(1) + 'px');
        bubble.style.setProperty('--o', (0.35 + Math.random() * 0.45).toFixed(2));
        sea.appendChild(bubble);
      }
    }
  }
  // 🫧 スクロールで節とカードを控えめに浮かび上がらせる
  if (!reduced && 'IntersectionObserver' in window) {
    var targets = document.querySelectorAll(
      '.section h2, .cards .card, .feature-list li, .steps > li, .table-wrap, .hero-grid .card');
    root.classList.add('reveal');
    var observer = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (!entry.isIntersecting) return;
        var el = entry.target;
        observer.unobserve(el);
        el.classList.add('in');
        // 💡 出現が終わったら遅延を外し、ホバーの反応を鈍らせない
        var delay = parseFloat(el.style.transitionDelay) || 0;
        setTimeout(function () { el.style.transitionDelay = ''; }, delay * 1000 + 800);
      });
    }, { threshold: 0.08, rootMargin: '0px 0px -6% 0px' });
    targets.forEach(function (el) {
      el.classList.add('reveal-target');
      // 💡 同じ並びの中では少しずつ遅らせて、群れのように現れる
      var siblings = el.parentElement ? el.parentElement.children : [];
      var index = Array.prototype.indexOf.call(siblings, el);
      if (index > 0) el.style.transitionDelay = Math.min(index * 0.07, 0.28) + 's';
      observer.observe(el);
    });
  }
  // 🧭 スクロールしたらヘッダーに影を落として浮かせる
  var header = document.querySelector('.site-header');
  if (header) {
    var onScroll = function () {
      header.classList.toggle('scrolled', window.scrollY > 8);
    };
    window.addEventListener('scroll', onScroll, { passive: true });
    onScroll();
  }
})();
