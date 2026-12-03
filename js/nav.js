export function renderSidebar() {
  const sidebar = document.getElementById('sidebar');
  if (!sidebar) {
    return;
  }

  sidebar.innerHTML = `
    <div class="sidebar-logo">
      <h2>Wojtech</h2>
    </div>
    <nav class="sidebar-nav">
      <div class="nav-sections">
        <a href="#" class="nav-link active" data-page="dashboard" onclick="goTo('dashboard'); return false;">Dashboard</a>

        <div class="nav-headers">Training</div>
        <a href="#" class="nav-link" data-page="calisthenics" onclick="goTo('calisthenics'); return false;">Calisthenics</a>
        <a href="#" class="nav-link" data-page="languages" onclick="goTo('languages'); return false;">Languages</a>
        <a href="#" class="nav-link" data-page="coding" onclick="goTo('coding'); return false;">Coding</a>
        <a href="#" class="nav-link" data-page="cyber" onclick="goTo('cyber'); return false;">Cybersecurity</a>
        <a href="#" class="nav-link" data-page="habits" onclick="goTo('habits'); return false;">Habits</a>

        <div class="nav-header">Finance</div>
        <a href="#" class="nav-link" data-page="wallet" onclick="goTo('wallet'); return false;">Wallet</a>

        <div class="nav-header">Rubik's</div>
        <a href="#" class="nav-link" data-page="rubiks" onclick="goTo('rubiks'); return false;">Rubik's Cube</a>
      </div>
    </nav>
    <div class="sidebar-footer">
      <div class="streak-box">
        <span>Streak: 0</span>
      </div>
    </div>
  `;
}

export function goTo(page) {
  localStorage.setItem('wojtech_page', page);
  document.querySelectorAll('.page-section').forEach(section => {
    section.style.display = section.id === page ? 'block' : 'none';
  });

  document.querySelectorAll('.nav-link').forEach(link => {
    link.classList.toggle('active', link.dataset.page === page);
  });

  switch (page) {
    case 'rubiks': window.renderRubiks?.();
      break;
    case 'wallet': window.renderWallet?.();
      break;
  }
  closeSidebar();
}

export function toggleSidebar() {
  document.getElementById('sidebar')?.classList.toggle('open');
  document.getElementById('mobile-overlay')?.classList.toggle('active');
}

export function closeSidebar() {
  document.getElementById('sidebar')?.classList.remove('open');
  document.getElementById('mobile-overlay')?.classList.remove('active');
}
