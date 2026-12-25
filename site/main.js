// 🌸 テーマ切替とコピー
(function () {
  var root = document.documentElement;
  var toggle = document.getElementById('theme-toggle');
  function label() {
    toggle.textContent = root.dataset.theme === 'light' ? '🌙 月夜' : '🌸 明け方';
  }
  label();
  toggle.addEventListener('click', function () {
    root.dataset.theme = root.dataset.theme === 'light' ? 'dark' : 'light';
    try { localStorage.setItem('sabalang-theme', root.dataset.theme); } catch (e) {}
    label();
  });
  document.querySelectorAll('.copy').forEach(function (button) {
    button.addEventListener('click', function () {
      var target = document.getElementById(button.dataset.copy);
      if (!target) return;
      var done = function () {
        var before = button.textContent;
        button.textContent = 'コピー済み';
        setTimeout(function () { button.textContent = before; }, 1600);
      };
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(target.innerText).then(done, done);
      } else { done(); }
    });
  });
})();
