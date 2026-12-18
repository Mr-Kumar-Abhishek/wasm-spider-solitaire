(() => {
  const SUITS = ['♠', '♥', '♣', '♦'];
  const RANKS = ['', 'A', '2', '3', '4', '5', '6', '7', '8', '9', '10', 'J', 'Q', 'K'];

  let wasm = null;
  let currentSeed = 123456;
  let suitsMode = 1;
  let selected = null; // { col, idx }

  const scoreEl = document.getElementById('scoreVal');
  const movesEl = document.getElementById('movesVal');
  const runsEl = document.getElementById('runsVal');
  const seedEl = document.getElementById('seedVal');
  const winBanner = document.getElementById('winBanner');
  const msgBanner = document.getElementById('msgBanner');
  const tableauRow = document.getElementById('tableauRow');
  const btnSuits = document.getElementById('btnSuits');
  const btnDealRow = document.getElementById('btnDealRow');

  function unpackCard(packed) {
    return {
      faceUp: (packed & 0x80) !== 0,
      suit: (packed >> 4) & 0x03,
      rank: packed & 0x0f,
    };
  }

  function makeCardEl(packed, isSelected) {
    const c = unpackCard(packed);
    const el = document.createElement('div');
    el.className = 'card';
    if (!c.faceUp) {
      el.classList.add('back');
      return el;
    }
    if (c.suit === 1 || c.suit === 3) el.classList.add('red');
    if (isSelected) el.classList.add('selected');
    const label = `${RANKS[c.rank]}${SUITS[c.suit]}`;
    el.innerHTML = `<div class="card-corner">${label}</div><div class="card-center">${SUITS[c.suit]}</div>`;
    return el;
  }

  function render() {
    if (!wasm) return;
    scoreEl.textContent = String(wasm.sp_score());
    movesEl.textContent = String(wasm.sp_moves());
    runsEl.textContent = `${wasm.sp_completed()}/8`;
    seedEl.textContent = String(currentSeed);
    btnSuits.textContent = `${suitsMode} Suit${suitsMode > 1 ? 's' : ''}`;
    btnDealRow.textContent = `Deal (${wasm.sp_stock_deals()})`;
    winBanner.classList.toggle('hidden', wasm.sp_is_won() === 0);

    tableauRow.innerHTML = '';
    const isMobile = window.innerWidth <= 640;
    const stepPx = isMobile ? 14 : 22;
    for (let t = 0; t < 10; t++) {
      const colEl = document.createElement('div');
      colEl.className = 'tab-col';
      const len = wasm.sp_tab_len(t);
      for (let i = 0; i < len; i++) {
        const packed = wasm.sp_tab_card(t, i);
        const isSel = selected && selected.col === t && i >= selected.idx;
        const cardEl = makeCardEl(packed, isSel);
        cardEl.style.top = `${i * stepPx}px`;
        cardEl.addEventListener('click', (e) => {
          e.stopPropagation();
          onCardClick(t, i, unpackCard(packed).faceUp);
        });
        colEl.appendChild(cardEl);
      }
      colEl.addEventListener('click', () => onEmptyClick(t));
      tableauRow.appendChild(colEl);
    }
  }

  function onEmptyClick(dstCol) {
    if (selected && wasm.sp_move(selected.col, selected.idx, dstCol) === 1) {
      selected = null;
      msgBanner.classList.add('hidden');
      render();
      return;
    }
    selected = null;
    render();
  }

  function onCardClick(t, i, faceUp) {
    if (selected) {
      if (selected.col === t && selected.idx === i) {
        selected = null;
        render();
        return;
      }
      if (wasm.sp_move(selected.col, selected.idx, t) === 1) {
        selected = null;
        msgBanner.classList.add('hidden');
        render();
        return;
      }
    }
    if (faceUp) {
      selected = { col: t, idx: i };
    } else {
      selected = null;
    }
    render();
  }

  function startDeal(seed, suits) {
    currentSeed = seed >>> 0;
    suitsMode = suits === 2 || suits === 4 ? suits : 1;
    selected = null;
    msgBanner.classList.add('hidden');
    wasm.sp_init(currentSeed, 0, suitsMode);
    const url = new URL(window.location.href);
    url.searchParams.set('seed', String(currentSeed));
    url.searchParams.set('suits', String(suitsMode));
    window.history.replaceState({}, '', url.toString());
    render();
  }

  btnDealRow.addEventListener('click', () => {
    if (!wasm) return;
    selected = null;
    if (wasm.sp_deal() === 0) {
      msgBanner.classList.remove('hidden');
    } else {
      msgBanner.classList.add('hidden');
    }
    render();
  });

  btnSuits.addEventListener('click', () => {
    if (!wasm) return;
    const next = suitsMode === 1 ? 2 : suitsMode === 2 ? 4 : 1;
    startDeal(currentSeed, next);
  });

  document.getElementById('btnNewDeal').addEventListener('click', () => {
    if (!wasm) return;
    startDeal(Math.floor(Math.random() * 0xffffffff) + 1, suitsMode);
  });

  document.getElementById('btnCopySeed').addEventListener('click', (e) => {
    navigator.clipboard?.writeText(window.location.href);
    const btn = e.target;
    const old = btn.textContent;
    btn.textContent = 'Copied!';
    setTimeout(() => { btn.textContent = old; }, 1200);
  });

  async function boot() {
    const res = await fetch('./pkg/spider_wasm.wasm');
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasm = instance.exports;

    const params = new URLSearchParams(window.location.search);
    const seed = parseInt(params.get('seed') || '', 10) || (Math.floor(Math.random() * 999999) + 1);
    const suits = parseInt(params.get('suits') || '1', 10);
    startDeal(seed, suits);
  }

  boot().catch((err) => {
    winBanner.classList.remove('hidden');
    winBanner.textContent = `WASM load error: ${err.message}`;
  });
})();
